//! Large digits and pixel art for the mechanical display.
use crate::board::{ROWS, Sheet};
use crate::deck::{Ink, Leaf};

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
pub fn digits(time: &str, date: &str, seconds: &str) -> Sheet {
    const LEFT: usize = 3;
    const RIGHT: usize = 29;
    let mut sheet = Sheet::new();
    let white = Leaf::new('⬜', Ink::White);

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

    sheet.text(date, LEFT, ROWS - 1, Ink::White);
    sheet.text_right(seconds, RIGHT, ROWS - 1, Ink::Yellow);
    sheet
}

pub const NAMES: [&str; 7] = [
    "Berlin sunset",
    "Rainbow",
    "Hearts",
    "Waves",
    "Mount Fuji",
    "Red-eye",
    "Night sky",
];
pub const PICTURE_COUNT: usize = NAMES.len();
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
    [
        "BBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBB",
        "BBBBBBBBBBBBBBBBBBBBBBRRRBBBBBBB",
        "VVVVVVVVVVVVVWWWVVVVVRRRRRVVVVVV",
        "OOOOOOOOOOOOWWWWWOOOOORRROOOOOOO",
        "YYYYYYYYYYVVWVWVWVVYYYYYYYYYYYYY",
        "GGGGGGGGVVVVVVVVVVVVVGGGGGGGGGGG",
        "BBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBB",
        "BBBBBBBBBBVVVVVVVVVVBBBBBBBBBBBB",
    ],
    [
        ".............WW.................",
        "..............WW................",
        ".......WW......WWW..............",
        "........WWWWWWWWWWWWWWWW........",
        ".........WWWWWWWWWWWWWWWW.......",
        "...............WWW..............",
        "..............WW................",
        ".............WW.................",
    ],
    [
        ".....W.................WW.......",
        "..............W.......WW........",
        "..W...................WW....W...",
        ".........W..........W..WWW......",
        ".................W..............",
        "...V..VVV.....V..VVV.VVVVV..VV..",
        "VVVVVVVVVVVVVVVVVVVVVVVVVVVVVVVV",
        "BBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBB",
    ],
];

pub fn picture(index: usize) -> Sheet {
    let mut sheet = Sheet::new();
    paint(&mut sheet, &PICTURES[index % PICTURE_COUNT], 0);
    sheet
}
pub fn paint(sheet: &mut Sheet, image: &[&str; ROWS], left: usize) {
    for (row, line) in image.iter().enumerate() {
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
            sheet.set(left + column, row, Leaf::new(leaf, Ink::White));
        }
    }
}

pub const PAINTS: [u32; 8] = [
    0xe9e6dc, 0xc8261b, 0xe4761b, 0xf0bd1e, 0x3f9a45, 0x2a62b8, 0x7b479b, 0x0c0c0d,
];
pub fn preview(i: usize) -> rune::Pixels {
    let pixels = rune::Pixels::new();
    let mut rgba = Vec::new();
    for c in PICTURES[i].iter().flat_map(|line| line.chars()) {
        let color = PAINTS["WROYGBV".find(c).unwrap_or(7)];
        rgba.extend_from_slice(&(color << 8 | 255).to_be_bytes());
    }
    pixels.set(crate::board::COLUMNS as u32, ROWS as u32, rgba);
    pixels
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn large_digits_fit() {
        let sheet = digits("2107", "WED 16 DEC", "05");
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
