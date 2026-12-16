//! A made-up timetable for previews, tests and footage. It works offline and never changes.

use chrono::{DateTime, Duration, Local};

use crate::trains::Train;

/// Minutes after the hour, train, destination, platform.
const HOURLY: [(i64, &str, &str, &str); 12] = [
    (2, "RE 1", "Magdeburg Hbf", "14"),
    (6, "ICE 703", "München Hbf", "1"),
    (9, "FEX", "Flughafen BER", "2"),
    (16, "ICE 1006", "Hamburg-Altona", "7"),
    (21, "EC 177", "Praha hl.n.", "2"),
    (28, "RE 5", "Rostock Hbf", "5"),
    (33, "ICE 545", "Köln Hbf", "12"),
    (37, "IC 2431", "Dresden Hbf", "1"),
    (41, "EC 43", "Warszawa", "11"),
    (46, "ICE 279", "Basel SBB", "13"),
    (52, "RE 3", "Stralsund Hbf", "6"),
    (57, "NJ 457", "Wien Hbf", "3"),
];

pub fn departures(start: DateTime<Local>, now: DateTime<Local>) -> Vec<Train> {
    let hour = start - Duration::minutes(i64::from(chrono::Timelike::minute(&start)));
    (0..48)
        .flat_map(|h| HOURLY.iter().map(move |row| (h, row)))
        .map(|(h, &(minute, name, destination, platform))| Train {
            planned: hour + Duration::hours(h) + Duration::minutes(minute),
            delay: match name {
                "EC 177" => 15,
                "ICE 545" => 5,
                _ => 0,
            },
            name: name.into(),
            destination: destination.into(),
            platform: platform.into(),
            cancelled: name == "RE 5",
        })
        .filter(|t| !t.is_gone(now))
        .take(20)
        .collect()
}
