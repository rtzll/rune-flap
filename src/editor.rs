//! The page you write and paint on.

use crate::board::{COLUMNS, ROWS, Sheet};
use crate::deck::{Ink, Leaf, fold};

/// Typed lines start here and wrap the same distance from the right edge.
const MARGIN: usize = 2;
const FIRST_ROW: usize = 2;

const GREETING: &str = "\n\nHELLO WORLD\n\nTYPE SOMETHING!\n\n🟥🟥🟧🟧🟨🟨🟩🟩🟦🟦🟪🟪";

pub struct Editor {
    pub sheet: Sheet,
    pub cursor: (usize, usize),
    /// The next key replaces everything, as typing over a selection does.
    fresh: bool,
}

impl Editor {
    pub fn new(saved: Option<String>) -> Self {
        let mut editor = Self {
            sheet: Sheet::new(),
            cursor: (MARGIN, FIRST_ROW),
            fresh: true,
        };
        match saved {
            Some(text) => editor.sheet = rows(&text),
            None => editor.sheet = centered(GREETING),
        }
        editor
    }

    /// The whole board as text, for saving.
    pub fn save(&self) -> String {
        let rows: Vec<_> = (0..ROWS).map(|r| self.sheet.row(r)).collect();
        rows.join("\n")
    }

    /// Called when the page opens.
    pub fn refresh(&mut self) {
        self.fresh = true;
        self.cursor = (MARGIN, FIRST_ROW);
    }

    fn begin(&mut self) {
        if self.fresh {
            self.sheet = Sheet::new();
            self.cursor = (MARGIN, FIRST_ROW);
            self.fresh = false;
        }
    }

    pub fn type_text(&mut self, text: &str) {
        self.begin();
        for c in fold(text).chars() {
            self.sheet
                .set(self.cursor.0, self.cursor.1, Leaf::new(c, Ink::White));
            if self.cursor.0 + 1 < COLUMNS - MARGIN {
                self.cursor.0 += 1;
            } else {
                self.new_line();
            }
        }
    }

    pub fn new_line(&mut self) {
        self.begin();
        self.cursor = (MARGIN, (self.cursor.1 + 1) % ROWS);
    }

    pub fn backspace(&mut self) {
        // Typing and deleting right away should not wipe what was there.
        self.fresh = false;
        self.step(-1, 0);
        self.sheet.set(self.cursor.0, self.cursor.1, Leaf::BLANK);
    }

    /// Moves the cursor; it wraps at the edges.
    pub fn step(&mut self, columns: isize, rows: isize) {
        self.fresh = false;
        let cells = (COLUMNS * ROWS) as isize;
        let at = (self.cursor.1 * COLUMNS + self.cursor.0) as isize;
        let at = (at + columns + rows * COLUMNS as isize).rem_euclid(cells) as usize;
        self.cursor = (at % COLUMNS, at / COLUMNS);
    }

    pub fn place(&mut self, cell: (usize, usize)) {
        self.fresh = false;
        self.cursor = cell;
    }

    /// Paints every cell on the way between two pointer positions.
    pub fn paint(&mut self, from: (usize, usize), to: (usize, usize), leaf: Leaf) {
        self.fresh = false;
        let delta = |a: usize, b: usize| b as isize - a as isize;
        let (dx, dy) = (delta(from.0, to.0), delta(from.1, to.1));
        let steps = dx.abs().max(dy.abs());
        for i in 0..=steps {
            let along = |start: usize, d: isize| {
                (start as f32 + d as f32 * i as f32 / steps.max(1) as f32).round() as usize
            };
            self.sheet.set(along(from.0, dx), along(from.1, dy), leaf);
        }
    }

    pub fn clear(&mut self) {
        self.sheet = Sheet::new();
        self.cursor = (MARGIN, FIRST_ROW);
        self.fresh = false;
    }

    /// Replaces the board with pasted text, broken into lines and centred.
    pub fn paste(&mut self, text: &str) {
        self.sheet = centered(&wrap(&fold(text)));
        self.refresh();
    }

    /// Centres every line and the lines as a block.
    pub fn center(&mut self) {
        let text = self.save();
        let lines: Vec<_> = text.lines().map(str::trim).collect();
        let first = lines.iter().position(|l| !l.is_empty()).unwrap_or(0);
        let last = lines.iter().rposition(|l| !l.is_empty()).unwrap_or(0);
        self.sheet = centered(&lines[first..=last].join("\n"));
        self.fresh = false;
    }
}

fn rows(text: &str) -> Sheet {
    let mut sheet = Sheet::new();
    for (row, line) in text.lines().enumerate() {
        sheet.text(line, 0, row, Ink::White);
    }
    sheet
}

fn centered(text: &str) -> Sheet {
    let mut sheet = Sheet::new();
    let lines: Vec<_> = text.lines().take(ROWS).collect();
    let top = (ROWS - lines.len()) / 2;
    for (row, line) in lines.iter().enumerate() {
        let width = line.chars().count().min(COLUMNS);
        sheet.text(line, (COLUMNS - width) / 2, top + row, Ink::White);
    }
    sheet
}

fn wrap(text: &str) -> String {
    let mut out = Vec::new();
    for line in text.lines() {
        let mut current = String::new();
        for word in line.split_whitespace() {
            let width = current.chars().count() + 1 + word.chars().count();
            if !current.is_empty() && width > COLUMNS {
                out.push(std::mem::take(&mut current));
            }
            if !current.is_empty() {
                current.push(' ');
            }
            current.push_str(word);
        }
        out.push(current);
    }
    out.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(editor: &Editor) -> Vec<String> {
        let text = editor.save();
        text.lines()
            .map(|l| l.trim().to_owned())
            .filter(|l| !l.is_empty())
            .collect()
    }

    #[test]
    fn typing_replaces_the_old_message() {
        let mut editor = Editor::new(None);
        assert_eq!(lines(&editor)[0], "HELLO WORLD");
        editor.type_text("h");
        editor.type_text("i");
        editor.new_line();
        editor.type_text("du");
        editor.backspace();
        assert_eq!(lines(&editor), ["HI", "D"]);
    }

    #[test]
    fn moving_the_cursor_keeps_the_old_message() {
        let mut editor = Editor::new(Some("ABC".into()));
        editor.place((1, 0));
        editor.type_text("x");
        assert_eq!(lines(&editor), ["AXC"]);
        editor.step(-3, 0);
        assert_eq!(editor.cursor, (COLUMNS - 1, ROWS - 1));
    }

    #[test]
    fn what_is_saved_comes_back() {
        let mut editor = Editor::new(None);
        editor.paint((0, 0), (3, 0), Leaf::new('🟦', Ink::White));
        let copy = Editor::new(Some(editor.save()));
        assert!(copy.sheet == editor.sheet);
    }

    #[test]
    fn pasted_text_is_wrapped_and_centred() {
        let mut editor = Editor::new(None);
        editor.paste("Der Zug nach Wien fährt heute leider ohne Speisewagen");
        assert_eq!(
            lines(&editor),
            ["DER ZUG NACH WIEN FÄHRT HEUTE", "LEIDER OHNE SPEISEWAGEN"]
        );
        assert_eq!(editor.sheet.row(3).find("DER"), Some(1));
    }

    #[test]
    fn a_fast_stroke_leaves_no_gaps() {
        let mut editor = Editor::new(Some(String::new()));
        editor.paint((0, 0), (14, 7), Leaf::new('🟥', Ink::White));
        let painted = editor.save().chars().filter(|c| *c == '🟥').count();
        assert_eq!(painted, 15);
    }
}
