//! Large digits and pixel art for the mechanical display.
use crate::board::{ROWS, Sheet};
use crate::deck::{Ink, Leaf};
use chrono::{DateTime, Local};

const DIGITS: [[&str; 7]; 10] = [
    [
        "#####", "#...#", "#...#", "#...#", "#...#", "#...#", "#####",
    ],
    [
        "..#..", ".##..", "..#..", "..#..", "..#..", "..#..", ".###.",
    ],
    [
        "#####", "....#", "....#", "#####", "#....", "#....", "#####",
    ],
    [
        "#####", "....#", "....#", ".####", "....#", "....#", "#####",
    ],
    [
        "#...#", "#...#", "#...#", "#####", "....#", "....#", "....#",
    ],
    [
        "#####", "#....", "#....", "#####", "....#", "....#", "#####",
    ],
    [
        "#####", "#....", "#....", "#####", "#...#", "#...#", "#####",
    ],
    [
        "#####", "....#", "....#", "...#.", "..#..", "..#..", "..#..",
    ],
    [
        "#####", "#...#", "#...#", "#####", "#...#", "#...#", "#####",
    ],
    [
        "#####", "#...#", "#...#", "#####", "....#", "....#", "#####",
    ],
];

/// The time in digits seven leaves tall, with the date and the seconds underneath.
pub fn clock(now: DateTime<Local>) -> Sheet {
    const LEFT: usize = 3;
    const RIGHT: usize = 29;
    let mut sheet = Sheet::new();
    let white = Leaf::new('⬜', Ink::White);
    let time = now.format("%H%M").to_string();
    for (digit, column) in time.bytes().zip([LEFT, 9, 18, 24]) {
        for (row, line) in DIGITS[usize::from(digit - b'0')].iter().enumerate() {
            for (i, _) in line.bytes().enumerate().filter(|(_, b)| *b == b'#') {
                sheet.set(column + i, row, white);
            }
        }
    }
    let amber = Leaf::new('🟧', Ink::White);
    for row in [2, 4] {
        sheet.set(15, row, amber);
        sheet.set(16, row, amber);
    }
    let date = now.format("%a %d %b").to_string().to_uppercase();
    sheet.text(&date, LEFT, ROWS - 1, Ink::White);
    sheet.text_right(&now.format("%S").to_string(), RIGHT, ROWS - 1, Ink::Yellow);
    sheet
}

pub const PICTURE_COUNT: usize = 4;
/// Pictures in painted leaves: white, red, orange, yellow, green, blue, violet and blank.
const PICTURES: [[&str; ROWS]; PICTURE_COUNT] = [
    // The television tower at sunset.
    [
        "BBBBBBBBBBBBBBBBBBBBBBB.BBBBBBBB",
        "BBBBBBBBBBBBBBBBBBBBBBB.BBBBBBBB",
        "VVVVVVVVVVVVVVVVVVVVVV...VVVVVVV",
        "VVVVVVVVVVVVVVVVVVVVVV...VVVVVVV",
        "RRRRRRRYYYYRRRRRRRRRRRR.RRRRRRRR",
        "RRRRRRYYYYYYRRRRRR..RRR.RRRRR.RR",
        "OO.OOOYYYYYYOO.OOO..O.....OOO.OO",
        "................................",
    ],
    // A rainbow over the sea.
    [
        "...........RRRRRRRRRR...........",
        "........RRROOOOOOOOOORRR........",
        "......RROOOYYYYYYYYYYOOORR......",
        ".....ROOYYYGGGGGGGGGGYYYOOR.....",
        "....ROYYGGGBBBBBBBBBBGGGYYOR....",
        "...ROYGGBBBVVVVVVVVVVBBBGGYOR...",
        "WW.ROYGBVVV..........VVVBGYOR.WW",
        "BBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBB",
    ],
    // Two hearts.
    [
        "................................",
        "...RR...RR...........OO...OO....",
        "..RRRR.RRRR.........OOOO.OOOO...",
        "..RRRRRRRRR.........OOOOOOOOO...",
        "...RRRRRRR...........OOOOOOO....",
        "....RRRRR.............OOOOO.....",
        "......R.................O.......",
        "................................",
    ],
    // Waves.
    [
        "RROOYYGGBBVVBBGGYYOORROOYYGGBBVV",
        "ROOYYGGBBVVBBGGYYOORROOYYGGBBVVB",
        "OOYYGGBBVVBBGGYYOORROOYYGGBBVVBB",
        "OYYGGBBVVBBGGYYOORROOYYGGBBVVBBG",
        "YYGGBBVVBBGGYYOORROOYYGGBBVVBBGG",
        "YGGBBVVBBGGYYOORROOYYGGBBVVBBGGY",
        "GGBBVVBBGGYYOORROOYYGGBBVVBBGGYY",
        "GBBVVBBGGYYOORROOYYGGBBVVBBGGYYO",
    ],
];

pub fn picture(index: usize) -> Sheet {
    let mut sheet = Sheet::new();
    for (row, line) in PICTURES[index % PICTURE_COUNT].iter().enumerate() {
        for (column, paint) in line.chars().enumerate() {
            let leaf = match paint {
                'W' => '⬜',
                'R' => '🟥',
                'O' => '🟧',
                'Y' => '🟨',
                'G' => '🟩',
                'B' => '🟦',
                'V' => '🟪',
                _ => ' ',
            };
            sheet.set(column, row, Leaf::new(leaf, Ink::White));
        }
    }
    sheet
}

#[cfg(test)]
mod tests {
    use chrono::TimeZone;

    use super::*;

    fn at(hour: u32, minute: u32) -> DateTime<Local> {
        Local
            .with_ymd_and_hms(2026, 12, 16, hour, minute, 5)
            .unwrap()
    }

    #[test]
    fn the_clock_shows_date_and_seconds() {
        let sheet = clock(at(21, 7));
        assert_eq!(sheet.row(7).trim_end(), "   WED 16 DEC              05");
        assert_eq!(sheet.get(3, 0).char(), '⬜');
        assert_eq!(sheet.get(9, 0).char(), ' ');
    }

    #[test]
    fn pictures_cover_the_board() {
        for picture in PICTURES {
            assert!(picture.iter().all(|row| row.len() == crate::board::COLUMNS));
        }
    }
}
