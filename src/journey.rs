//! A short told entirely by the board. The camera tracks positions in the grid,
//! so the framing survives window resizing and changes in display scale.
use crate::{
    board::{Board, COLUMNS, Landing, ROWS, Sheet},
    deck::Ink,
    departures::departures,
    pages,
};

pub const LENGTH: f64 = 22.;
const BOARDING: f64 = 4.7;
const TAKEOFF: f64 = 5.9;
const ROLL: f64 = 7.3;
const CLOCK: f64 = 10.;
const SKYLINE: f64 = 13.4;
const DUSK: f64 = 16.;
const ARRIVAL: f64 = 18.5;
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
            // Once boarding begins, cut directly between painted scenes.
            // Only the moving plane needs synchronous changes across columns.
            board.short_decks(false, t >= BOARDING);
            board.turn_to(&target, !(ROLL..CLOCK).contains(&t));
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
        // A short push towards the destination as the other flights clear.
        let focus = ease(3.2, 5.6) - ease(TAKEOFF, ROLL);
        let arrival = ease(ARRIVAL, 21.4);
        let twilight = ease(15., 17.) - ease(ARRIVAL, 19.5);
        [
            1. / (1. - 0.53 * focus - 0.14 * arrival),
            16. + focus,
            4. - 1.5 * focus,
            1. - 0.28 * twilight,
        ]
    }
}

fn scene(t: f64) -> Sheet {
    let mut sheet = Sheet::new();
    if t < 0.2 {
        return sheet;
    }
    if t < TAKEOFF {
        if t < BOARDING {
            sheet = departures(0, 0.);
            sheet.text("A12", 29, 1, Ink::White);
            sheet.text(&sheet.row(2), 0, 2, Ink::Yellow);
        } else {
            // Keep the six destination flaps in place as the timetable falls away.
            sheet.text("BERLIN", 14, 2, Ink::Yellow);
        }
    } else if t < CLOCK {
        let plane = pages::picture(5);
        let flight = ((t - ROLL) / (CLOCK - ROLL - 0.2)).clamp(0., 1.);
        let shift = (26. * flight * flight) as usize;
        for row in 0..ROWS {
            for col in 0..COLUMNS {
                sheet.set(col + shift, row, plane.get(col, row));
            }
        }
    } else if t < SKYLINE {
        sheet = pages::digits(if t < 12. { "2139" } else { "2140" }, "BA 986", "BERLIN");
    } else if t < DUSK {
        sheet = pages::picture(0);
    } else if t < ARRIVAL {
        // The same Fernsehturm silhouette after sunset, with its beacon lit.
        pages::paint(
            &mut sheet,
            &[
                ".....W.................R........",
                "..............W.................",
                "BBBWBBBBBBBBBBBBBBBBBB...BBBBWBB",
                "BBBBBBBBBBBBBBBBBBBBBB...BBBBBBB",
                "VVVVVVVVVVVVVVVVVVVVVVV.VVVVVVVV",
                "VVVVVVVVVVVVVVVVVV..VVV.VVVVV.VV",
                "RR.RRRRRRRRRRRRRRR..R.....RRR.RR",
                "..Y.....Y...Y.....Y...Y.Y...Y...",
            ],
            0,
        );
    } else {
        pages::paint(
            &mut sheet,
            &[
                "", ".RR..RR.", "RRRRRRRR", ".RRRRRR.", "...RR...", "", "", "",
            ],
            12,
        );
        sheet.text("WELCOME TO", 8, 6, Ink::White);
        sheet.text("BERLIN", 19, 6, Ink::Yellow);
    }
    sheet
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn boarding_isolates_the_same_flight_that_lands_in_berlin() {
        let board = scene(4.);
        let boarding = scene(5.5);
        assert!(board.row(2).contains("BA 986  BERLIN"));
        assert_eq!(boarding.row(2).trim(), "BERLIN");
        for col in 14..20 {
            assert_eq!(board.get(col, 2), boarding.get(col, 2));
        }
        assert!(boarding.row(1).trim().is_empty());
        assert!(scene(CLOCK).row(7).contains("BERLIN"));
        assert_eq!(scene(SKYLINE), pages::picture(0));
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
        assert_eq!(shown.row(6).trim(), "WELCOME TO BERLIN");
        let mut paused = Journey {
            paused: true,
            ..Default::default()
        };
        paused.advance(1., &mut board, &mut shown);
        assert_eq!(paused.elapsed, 0.);
    }
}
