//! Each column is a sixteenth note. Rows use different resonances of the same mechanism.
use crate::board::{COLUMNS, Landing, ROWS, Sheet};
use crate::deck::{COLORS, Ink, Leaf};

pub struct Music {
    pub pattern: [u32; ROWS],
    pub bpm: u32,
    pub step: Option<usize>,
    next: f64,
    stroke: bool,
}
impl Default for Music {
    fn default() -> Self {
        Self {
            pattern: [
                0x44444444, 0x00080008, 0x80000080, 0x01000100, 0x10101010, 0x00400040, 0x00008000,
                0x11111111,
            ],
            bpm: 108,
            step: None,
            next: 0.,
            stroke: false,
        }
    }
}
impl Music {
    pub fn tempo(&mut self, delta: i32) {
        self.bpm = self.bpm.saturating_add_signed(delta).clamp(50, 180);
    }
    pub fn toggle(&mut self, now: f64) {
        if self.step.is_some() {
            self.step = None;
        } else {
            self.step = Some(COLUMNS - 1);
            self.next = now;
        }
    }
    pub fn touch(&mut self, (x, y): (usize, usize), began: bool) {
        if began {
            self.stroke = self.pattern[y] & (1 << x) == 0;
        }
        if self.stroke {
            self.pattern[y] |= 1 << x;
        } else {
            self.pattern[y] &= !(1 << x);
        }
    }
    pub fn sheet(&self) -> Sheet {
        let mut sheet = Sheet::new();
        for (row, bits) in self.pattern.iter().enumerate() {
            let color = Leaf::new(COLORS[(row + 1) % COLORS.len()], Ink::White);
            for col in 0..COLUMNS {
                if bits & (1 << col) != 0 {
                    sheet.set(col, row, color);
                }
            }
        }
        sheet
    }
    pub fn tick(&mut self, now: f64) -> Vec<Landing> {
        let Some(step) = self.step else {
            return Vec::new();
        };
        if now < self.next {
            return Vec::new();
        }
        // Keep the original phase after dropped frames, skipping missed beats.
        let period = 15. / self.bpm as f64;
        let advance = 1 + ((now - self.next) / period).floor() as usize;
        let column = (step + advance) % COLUMNS;
        self.step = Some(column);
        self.next += advance as f64 * period;
        self.pattern
            .iter()
            .enumerate()
            .filter(|(_, bits)| **bits & (1 << column) != 0)
            .map(|(row, _)| Landing {
                at: 0.,
                column,
                last: true,
                track: Some(row),
            })
            .collect()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn step_grid_and_transport() {
        let mut m = Music {
            pattern: [0; 8],
            bpm: 120,
            ..Default::default()
        };
        m.touch((0, 3), true);
        m.touch((1, 3), false);
        m.toggle(0.);
        assert_eq!(m.tick(0.)[0].track, Some(3));
        assert!(m.tick(0.1).is_empty());
        assert_eq!(m.tick(0.125)[0].column, 1);
        assert_eq!(m.tick(4.)[0].column, 0);
        m.toggle(4.);
        assert!(m.tick(5.).is_empty());
        m.touch((0, 3), true);
        assert_eq!(m.pattern[3], 2);
    }
}
