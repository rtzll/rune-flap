//! Fictional, repeating timetables. Each board runs on its own show clock.
use crate::board::{COLUMNS, ROWS, Sheet};
use crate::deck::Ink;

pub struct Terminal {
    pub name: &'static str,
    heading: &'static str,
    label: &'static str,
    routes: [(&'static str, &'static str, &'static str); 8],
}

pub const TERMINALS: [Terminal; 3] = [
    Terminal {
        name: "London",
        heading: "LONDON HEATHROW",
        label: "GATE",
        routes: [
            ("BA 117", "NEW YORK", "A12"),
            ("BA 986", "BERLIN", "B12"),
            ("AF 011", "PARIS", "C21"),
            ("SQ 321", "SINGAPORE", "A04"),
            ("EK 002", "DUBAI", "B16"),
            ("QF 010", "PERTH", "C03"),
            ("LH 247", "FRANKFURT", "A09"),
            ("AC 855", "TORONTO", "B08"),
        ],
    },
    Terminal {
        name: "Berlin",
        heading: "BERLIN HBF",
        label: "TRACK",
        routes: [
            ("ICE 24", "HAMBURG", "7"),
            ("EC 177", "PRAGUE", "2"),
            ("RE 5", "ROSTOCK", "5"),
            ("ICE 545", "COLOGNE", "12"),
            ("IC 2431", "DRESDEN", "1"),
            ("EC 43", "WARSAW", "11"),
            ("ICE 279", "BASEL", "13"),
            ("NJ 457", "VIENNA", "3"),
        ],
    },
    Terminal {
        name: "Tokyo",
        heading: "TOKYO HANEDA",
        label: "GATE",
        routes: [
            ("NH 841", "SINGAPORE", "108"),
            ("JL 006", "NEW YORK", "114"),
            ("CX 549", "HONG KONG", "105"),
            ("NH 211", "LONDON", "109"),
            ("JL 051", "SYDNEY", "111"),
            ("KE 720", "SEOUL", "142"),
            ("JL 079", "HO CHI MINH", "112"),
            ("NH 849", "BANGKOK", "147"),
        ],
    },
];

fn time(minutes: usize) -> String {
    format!("{:02}:{:02}", minutes / 60 % 24, minutes % 60)
}

pub fn departures(terminal: usize, seconds: f64) -> Sheet {
    let source = &TERMINALS[terminal];
    let mut sheet = Sheet::new();
    let elapsed = seconds as usize / 60;
    let start = 18 * 60 + 42;
    sheet.text(&time(start + elapsed), 0, 0, Ink::Yellow);
    sheet.text(source.heading, 6, 0, Ink::Yellow);
    sheet.text_right(source.label, COLUMNS, 0, Ink::Yellow);
    for row in 1..ROWS {
        let n = (elapsed + 1) / 5 + row - 1;
        let (code, destination, place) = source.routes[n % source.routes.len()];
        sheet.text(&time(start + 3 + n * 5), 0, row, Ink::White);
        sheet.text(code, 6, row, Ink::White);
        sheet.text(destination, 14, row, Ink::White);
        sheet.text_right(
            place,
            COLUMNS,
            row,
            if row == 1 { Ink::Yellow } else { Ink::White },
        );
    }
    sheet
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn schedules_roll_and_wrap() {
        let board = departures(0, 0.);
        assert_eq!(board.row(2), "18:50 BA 986  BERLIN         B12");
        assert!(departures(0, 240.).row(1).contains("BERLIN"));
        assert!(
            departures(1, 318. * 60.)
                .row(0)
                .starts_with("00:00 BERLIN HBF")
        );
        for (i, t) in TERMINALS.iter().enumerate() {
            for (row, (_, city, gate)) in t.routes.iter().take(7).enumerate() {
                let line = departures(i, 0.).row(row + 1);
                assert!(line.contains(city) && line.ends_with(gate))
            }
        }
    }
}
