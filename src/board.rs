//! The mechanics: one module per character, each dropping its leaves until the right one shows.

use std::f32::consts::PI;

use rune::Pixels;

use crate::deck::{Ink, Leaf};

pub const COLUMNS: usize = 32;
pub const ROWS: usize = 8;
const CELLS: usize = COLUMNS * ROWS;

/// Leaves a module drops per second.
const RATE: f32 = 17.0;
/// How long the last leaf takes to come to rest.
const BOUNCE_SECONDS: f32 = 0.16;

/// What the board should show.
#[derive(Clone, Debug, PartialEq)]
pub struct Sheet([Leaf; CELLS]);

impl Sheet {
    pub fn new() -> Self {
        Self([Leaf::BLANK; CELLS])
    }

    pub fn get(&self, column: usize, row: usize) -> Leaf {
        self.0[row * COLUMNS + column]
    }

    pub fn set(&mut self, column: usize, row: usize, leaf: Leaf) {
        if column < COLUMNS && row < ROWS {
            self.0[row * COLUMNS + column] = leaf;
        }
    }

    /// Prints text from `column` on, cut off at the edge of the board.
    pub fn text(&mut self, text: &str, column: usize, row: usize, ink: Ink) {
        for (i, c) in text.chars().enumerate() {
            self.set(column + i, row, Leaf::new(c, ink));
        }
    }

    /// Prints text that ends just before `end`.
    pub fn text_right(&mut self, text: &str, end: usize, row: usize, ink: Ink) {
        let column = end.saturating_sub(text.chars().count());
        self.text(text, column, row, ink);
    }

    pub fn row(&self, row: usize) -> String {
        (0..COLUMNS).map(|c| self.get(c, row).char()).collect()
    }
}

/// A leaf hitting the stack, for the sound.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Landing {
    /// Seconds after the start of the step.
    pub at: f32,
    pub column: usize,
    /// The module stops here.
    pub last: bool,
    pub track: Option<usize>,
}

#[derive(Clone)]
struct Module {
    /// The leaf on show before and after the fall in progress.
    from: Leaf,
    to: Leaf,
    target: Leaf,
    binary: bool,
    motion: Motion,
    /// Seconds until a module at rest starts to turn.
    wait: f32,
    /// No two motors run at quite the same speed.
    speed: f32,
    /// How far the leaf turned in the last step, for motion blur.
    sweep: f32,
}

#[derive(Clone, Copy, PartialEq)]
enum Motion {
    Rest,
    /// How much of the fall is done, 0..1.
    Fall(f32),
    /// Seconds since the last leaf landed.
    Bounce(f32),
}

impl Module {
    /// The moving leaf's angle: 0 standing up, pi lying on the lower stack.
    fn angle(&self) -> f32 {
        match self.motion {
            Motion::Rest => PI,
            // Let go slowly, then pulled down by its own weight.
            Motion::Fall(p) => PI * p * (0.3 + 0.7 * p),
            Motion::Bounce(t) => PI - 0.30 * (t * PI / 0.075).sin().abs() * (-t / 0.045).exp(),
        }
    }

    fn step(&mut self, dt: f32, mut land: impl FnMut(f32, bool)) {
        let before = self.angle();
        let mut left = dt;
        self.sweep = 0.0;
        if self.to != self.target && !matches!(self.motion, Motion::Fall(_)) {
            let waited = self.wait.min(left);
            self.wait -= waited;
            left -= waited;
            if self.wait > 0.0 {
                return;
            }
            self.release();
        }
        let period = 1.0 / (RATE * self.speed);
        let mut landed = false;
        while left > 0.0 {
            match &mut self.motion {
                Motion::Rest => return,
                Motion::Bounce(t) => {
                    *t += left;
                    if *t >= BOUNCE_SECONDS {
                        self.motion = Motion::Rest;
                        self.from = self.to;
                    }
                    return;
                }
                Motion::Fall(p) => {
                    let rest = (1.0 - *p) * period;
                    if rest > left {
                        *p += left / period;
                        let start = if landed { 0.0 } else { before % PI };
                        self.sweep = self.angle() - start;
                        return;
                    }
                    left -= rest;
                    landed = true;
                    let last = self.to == self.target;
                    land(dt - left, last);
                    if last {
                        self.motion = Motion::Bounce(0.0);
                    } else {
                        self.release();
                    }
                }
            }
        }
    }

    fn release(&mut self) {
        self.from = self.to;
        // A two-leaf drum keeps clock digits and percussion pads responsive.
        self.to = if self.binary {
            self.target
        } else {
            self.from.next(self.target)
        };
        self.motion = Motion::Fall(0.0);
    }
}

pub struct Board {
    modules: Vec<Module>,
    /// Two texels per module: the leaves before and after, then the angle and its sweep.
    pub state: Pixels,
}

impl Board {
    pub fn new() -> Self {
        let modules = (0..CELLS)
            .map(|i| Module {
                from: Leaf::BLANK,
                to: Leaf::BLANK,
                target: Leaf::BLANK,
                binary: false,
                motion: Motion::Rest,
                wait: 0.0,
                speed: 0.94 + 0.12 * scatter(i),
                sweep: 0.0,
            })
            .collect();
        let board = Self {
            modules,
            state: Pixels::new(),
        };
        board.upload();
        board
    }

    pub fn short_decks(&mut self, clock: bool, music: bool) {
        for (i, m) in self.modules.iter_mut().enumerate() {
            m.binary = music || (clock && i < COLUMNS * (ROWS - 1));
        }
    }

    /// Sends every module towards the sheet. With `ripple` they start from left to right instead
    /// of all at once.
    pub fn turn_to(&mut self, sheet: &Sheet, ripple: bool) {
        let mut changed = Vec::new();
        let mut first = f32::MAX;
        for (i, (module, &target)) in self.modules.iter_mut().zip(&sheet.0).enumerate() {
            if module.target == target {
                continue;
            }
            module.target = target;
            module.wait = if ripple {
                let (column, row) = (i % COLUMNS, i / COLUMNS);
                0.011 * column as f32 + 0.025 * row as f32 + 0.05 * scatter(i + 7)
            } else {
                0.0
            };
            first = first.min(module.wait);
            changed.push(i);
        }
        // The first one starts at once, wherever it is.
        for i in changed {
            self.modules[i].wait -= first;
        }
    }

    /// Moves the leaves on by `dt` seconds and returns those that landed. Returns `None` when the
    /// whole board is at rest.
    pub fn step(&mut self, dt: f32) -> Option<Vec<Landing>> {
        if self.is_still() {
            return None;
        }
        let mut landings = Vec::new();
        for (i, module) in self.modules.iter_mut().enumerate() {
            let column = i % COLUMNS;
            module.step(dt, |at, last| {
                landings.push(Landing {
                    at,
                    column,
                    last,
                    track: None,
                })
            });
        }
        self.upload();
        Some(landings)
    }

    pub fn is_still(&self) -> bool {
        self.modules
            .iter()
            .all(|m| m.motion == Motion::Rest && m.to == m.target)
    }

    /// The text on show, for screen readers.
    pub fn read(&self) -> String {
        self.modules
            .chunks(COLUMNS)
            .map(|row| row.iter().map(|m| m.target.char()).collect::<String>())
            .map(|row| row.split_whitespace().collect::<Vec<_>>().join(" "))
            .filter(|row| !row.is_empty())
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn upload(&self) {
        let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
        let mut texels = Vec::with_capacity(CELLS * 8);
        for m in &self.modules {
            let inks = m.from.ink as u8 + 2 * m.to.ink as u8;
            texels.extend([m.from.index, m.to.index, inks, 255]);
            texels.extend([byte(m.angle() / PI), byte(m.sweep / PI), 0, 255]);
        }
        self.state.set(2 * COLUMNS as u32, ROWS as u32, texels);
    }
}

/// A fixed pseudo-random number in 0..1 for module `i`.
fn scatter(i: usize) -> f32 {
    let x = (i as u32).wrapping_add(1).wrapping_mul(0x9e37_79b9);
    let x = (x ^ (x >> 15)).wrapping_mul(0x85eb_ca6b);
    ((x ^ (x >> 13)) & 0xffff) as f32 / 65535.0
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: f32 = 1.0 / 60.0;

    fn run(board: &mut Board) -> (usize, Vec<Landing>) {
        let mut landings = Vec::new();
        for frame in 0..600 {
            match board.step(FRAME) {
                Some(more) => landings.extend(more),
                None => return (frame, landings),
            }
        }
        panic!("the board never comes to rest");
    }

    #[test]
    fn clock_pixels_settle_before_the_next_tick() {
        let mut board = Board::new();
        board.short_decks(true, false);
        for c in ['⬜', ' ', '⬜'] {
            let mut s = Sheet::new();
            s.set(0, 0, Leaf::new(c, Ink::White));
            board.turn_to(&s, true);
            let (frames, hits) = run(&mut board);
            assert!(frames < 20);
            assert_eq!(hits.len(), 1);
        }
    }

    #[test]
    fn modules_stop_on_their_leaf() {
        let mut sheet = Sheet::new();
        sheet.text("GLEIS 9", 3, 2, Ink::Yellow);
        let mut board = Board::new();
        board.turn_to(&sheet, true);
        let (_, landings) = run(&mut board);
        assert_eq!(board.read(), "GLEIS 9");
        assert_eq!(landings.iter().filter(|l| l.last).count(), 6);
        assert!(landings.iter().all(|l| (0.0..=FRAME).contains(&l.at)));
    }

    #[test]
    fn frame_rate_does_not_change_the_number_of_leaves() {
        let mut sheet = Sheet::new();
        sheet.text("Z", 0, 0, Ink::White);
        for dt in [1.0 / 120.0, 1.0 / 24.0, 0.1] {
            let mut board = Board::new();
            board.turn_to(&sheet, false);
            let mut landings = 0;
            while let Some(more) = board.step(dt) {
                landings += more.len();
            }
            assert_eq!(landings, 26, "at {dt}");
        }
    }

    #[test]
    fn a_new_ink_takes_a_full_turn() {
        let mut board = Board::new();
        for ink in [Ink::White, Ink::Yellow] {
            let mut sheet = Sheet::new();
            sheet.text("A", 0, 0, ink);
            board.turn_to(&sheet, false);
            let (_, landings) = run(&mut board);
            assert_eq!(landings.len() == 1, ink == Ink::White);
            assert_eq!(board.modules[0].to, Leaf::new('A', ink));
        }
    }

    #[test]
    fn a_single_change_starts_at_once() {
        let mut sheet = Sheet::new();
        sheet.text("A", COLUMNS - 1, ROWS - 1, Ink::White);
        let mut board = Board::new();
        board.turn_to(&sheet, true);
        let (frames, _) = run(&mut board);
        assert!(frames < 16, "{frames} frames");
    }

    #[test]
    fn text_is_cut_off_at_the_edge() {
        let mut sheet = Sheet::new();
        sheet.text("ABCDEF", COLUMNS - 3, 0, Ink::White);
        sheet.text("XYZ", 0, ROWS, Ink::White);
        assert!(sheet.row(0).ends_with("  ABC"));
        assert_eq!(sheet.row(1).trim(), "");
    }
}
