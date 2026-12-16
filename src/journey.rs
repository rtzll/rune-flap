//! A short told entirely by the board. The camera tracks positions in the grid,
//! so the framing survives window resizing and changes in display scale.
use crate::{
    board::{Board, COLUMNS, Landing, ROWS, Sheet},
    deck::Ink,
    departures::departures,
    pages,
};

pub const LENGTH: f64 = 44.;
pub const WIDE: [f32; 4] = [1., 16., 4., 1.];

#[derive(Default)]
pub struct Journey {
    elapsed: f64,
    pub paused: bool,
}

impl Journey {
    pub fn finished(&self) -> bool {
        self.elapsed >= LENGTH
    }

    pub fn advance(
        &mut self,
        dt: f64,
        board: &mut Board,
        shown: &mut Sheet,
    ) -> Option<Vec<Landing>> {
        if self.paused || self.finished() {
            return None;
        }
        self.elapsed = (self.elapsed + dt).min(LENGTH);
        let t = self.elapsed;
        let target = scene(t);
        if target != *shown {
            // The plane and the illustrated scenes have two-sided, painted drums.
            board.short_decks(false, (18.0..37.0).contains(&t));
            board.turn_to(&target, !(18.0..22.0).contains(&t));
            *shown = target;
        }
        board.step(dt as f32)
    }

    pub fn camera(&self) -> [f32; 4] {
        let t = self.elapsed;
        let ease = |start: f64, end: f64| {
            let x = ((t - start) / (end - start)).clamp(0., 1.) as f32;
            x * x * (3. - 2. * x)
        };
        // Follow JL 044 to the gate. Interpolate the field of view to keep
        // the adjacent flaps in frame even at the edge of the board.
        let gate = ease(4.3, 7.3) - ease(12.1, 14.2);
        let arrival = ease(37.4, 43.);
        let moon = ease(26.4, 30.5) - ease(30.5, 33.);
        let light = 1. - 0.42 * moon;
        [
            1. / (1. - 0.866 * gate - 0.17 * arrival - 0.29 * moon),
            16. + 13.72 * gate + 2.2 * moon,
            4. - 1.5 * gate - 0.42 * moon,
            light,
        ]
    }
}

fn scene(t: f64) -> Sheet {
    let mut sheet = Sheet::new();
    if t < 0.4 {
        return sheet;
    }
    if t < 14.3 {
        sheet = departures(0, 0.);
        sheet.text("C14", 29, 1, Ink::White);
        sheet.text(&sheet.row(2), 0, 2, Ink::Yellow);
        if t >= 7.6 {
            sheet.text("A", 29, 2, Ink::Yellow);
        }
    } else if t < 22. {
        let plane = pages::picture(5);
        let flight = ((t - 18.6) / 3.2).clamp(0., 1.);
        let shift = (26. * flight * flight) as usize;
        for row in 0..ROWS {
            for col in 0..COLUMNS {
                sheet.set(col + shift, row, plane.get(col, row));
            }
        }
    } else if t < 27. {
        sheet = pages::digits(if t < 25. { "2359" } else { "0000" }, "JL 044", "TOKYO");
    } else if t < 32. {
        sheet = pages::picture(6);
    } else if t < 37. {
        sheet = pages::picture(4);
    } else {
        pages::paint(
            &mut sheet,
            &[
                "", ".RR..RR.", "RRRRRRRR", ".RRRRRR.", "...RR...", "", "", "",
            ],
            12,
        );
        sheet.text("WELCOME TO", 8, 6, Ink::White);
        sheet.text("TOKYO", 19, 6, Ink::Yellow);
    }
    sheet
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_the_gate_changes_before_takeoff() {
        let before = scene(7.);
        let mut after = scene(12.);
        assert!(after.row(2).ends_with("A12"));
        after.text("B", 29, 2, Ink::Yellow);
        assert_eq!(before, after);
    }

    #[test]
    fn film_settles_and_pauses() {
        let mut story = Journey::default();
        let mut board = Board::new();
        let mut shown = Sheet::new();
        for _ in 0..(LENGTH as usize * 60 + 1) {
            story.advance(1. / 60., &mut board, &mut shown);
        }
        assert!(story.finished() && board.is_still());
        assert_eq!(shown.row(6).trim(), "WELCOME TO TOKYO");
        let mut paused = Journey {
            paused: true,
            ..Default::default()
        };
        paused.advance(1., &mut board, &mut shown);
        assert_eq!(paused.elapsed, 0.);
    }
}
