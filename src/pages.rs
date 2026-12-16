//! Sets each page in leaves: the train departures, the clock and the pictures.

use chrono::{DateTime, Datelike, Local};

use crate::board::{COLUMNS, ROWS, Sheet};
use crate::deck::{Ink, Leaf, fold};
use crate::trains::{Station, Train};

const TRAIN: usize = 6;
const DESTINATION: usize = 14;
const DELAY_END: usize = 29;

/// A heading with the time, then one train per row.
pub fn departures(station: &Station, trains: &[Train], now: DateTime<Local>) -> Sheet {
    let mut sheet = Sheet::new();
    sheet.text(&now.format("%H:%M").to_string(), 0, 0, Ink::Yellow);
    sheet.text(&fold(station.name), TRAIN, 0, Ink::Yellow);
    sheet.text_right("GLEIS", COLUMNS, 0, Ink::Yellow);
    for (row, train) in (1..ROWS).zip(trains.iter().filter(|t| !t.is_gone(now))) {
        let time = train.planned.format("%H:%M").to_string();
        sheet.text(&time, 0, row, Ink::White);
        sheet.text(&train_name(&train.name), TRAIN, row, Ink::White);
        let note = if train.cancelled {
            sheet.text_right("AUSFALL", COLUMNS, row, Ink::Yellow);
            "AUSFALL".len()
        } else {
            sheet.text_right(&fold(&train.platform), COLUMNS, row, Ink::White);
            let note = match train.delay {
                0 => String::new(),
                minutes @ 1..100 => format!("+{minutes}"),
                minutes => format!("+{}H", minutes / 60),
            };
            sheet.text_right(&note, DELAY_END, row, Ink::Yellow);
            if note.is_empty() {
                COLUMNS - DELAY_END
            } else {
                COLUMNS - DELAY_END + note.len()
            }
        };
        let room = COLUMNS - note - 1 - DESTINATION;
        let name = fit(&fold(&train.destination), room);
        sheet.text(&name, DESTINATION, row, Ink::White);
    }
    sheet
}

/// A single centred line, for when there is nothing to list.
pub fn notice(station: &Station, message: &str, now: DateTime<Local>) -> Sheet {
    let mut sheet = departures(station, &[], now);
    sheet.text(&fold(message), TRAIN, 3, Ink::White);
    sheet
}

/// "ICE 1006" has one character too many for its column.
fn train_name(name: &str) -> String {
    let name = fold(name);
    let room = DESTINATION - TRAIN - 1;
    if name.chars().count() > room {
        name.replace(' ', "").chars().take(room).collect()
    } else {
        name
    }
}

/// Shortens a destination the way sign writers do before cutting it off.
fn fit(name: &str, room: usize) -> String {
    let mut name = name.to_owned();
    for (long, short) in [
        ("FLUGHAFEN", "FLUGH."),
        ("HAMBURG", "HH"),
        ("BERLIN ", ""),
        (" HBF", ""),
        ("/ODER", "/O"),
    ] {
        if name.chars().count() <= room {
            return name;
        }
        name = name.replace(long, short);
    }
    if name.chars().count() > room {
        name = name.chars().take(room - 1).collect::<String>() + ".";
    }
    name
}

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

const WEEKDAYS: [&str; 7] = ["MO", "DI", "MI", "DO", "FR", "SA", "SO"];
const MONTHS: [&str; 12] = [
    "JANUAR",
    "FEBRUAR",
    "MÄRZ",
    "APRIL",
    "MAI",
    "JUNI",
    "JULI",
    "AUGUST",
    "SEPTEMBER",
    "OKTOBER",
    "NOVEMBER",
    "DEZEMBER",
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
    let date = format!(
        "{} {}. {}",
        WEEKDAYS[now.weekday().num_days_from_monday() as usize],
        now.day(),
        MONTHS[now.month0() as usize],
    );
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
    use crate::{sample, trains::STATIONS};

    fn at(hour: u32, minute: u32) -> DateTime<Local> {
        Local
            .with_ymd_and_hms(2026, 12, 16, hour, minute, 5)
            .unwrap()
    }

    #[test]
    fn trains_line_up_under_the_heading() {
        let now = at(10, 14);
        let sheet = departures(&STATIONS[0], &sample::departures(now, now), now);
        let rows: Vec<_> = (0..ROWS).map(|r| sheet.row(r)).collect();
        assert_eq!(
            rows,
            [
                "10:14 BERLIN HBF           GLEIS",
                "10:16 ICE1006 HAMBURG-ALTONA   7",
                "10:21 EC 177  PRAHA HL.N. +15  2",
                "10:28 RE 5    ROSTOCK    AUSFALL",
                "10:33 ICE 545 KÖLN HBF     +5 12",
                "10:37 IC 2431 DRESDEN HBF      1",
                "10:41 EC 43   WARSZAWA        11",
                "10:46 ICE 279 BASEL SBB       13",
            ]
        );
    }

    #[test]
    fn long_destinations_are_shortened_before_they_are_cut() {
        assert_eq!(fit("FLUGHAFEN BER", 14), "FLUGHAFEN BER");
        assert_eq!(fit("FLUGHAFEN BER", 11), "FLUGH. BER");
        assert_eq!(fit("FRANKFURT/ODER", 11), "FRANKFURT/O");
        assert_eq!(fit("EISENHÜTTENSTADT", 14), "EISENHÜTTENST.");
    }

    #[test]
    fn the_clock_shows_date_and_seconds() {
        let sheet = clock(at(21, 7));
        assert_eq!(sheet.row(7).trim_end(), "   MI 16. DEZEMBER         05");
        assert_eq!(sheet.get(3, 0).char(), '⬜');
        assert_eq!(sheet.get(9, 0).char(), ' ');
    }

    #[test]
    fn pictures_cover_the_board() {
        for picture in PICTURES {
            assert!(picture.iter().all(|row| row.len() == COLUMNS));
        }
    }
}
