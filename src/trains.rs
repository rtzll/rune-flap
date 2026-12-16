//! Long-distance and regional trains from Berlin's main stations, from the public BVG REST API
//! (<https://v6.bvg.transport.rest>).

use std::time::Duration;

use chrono::{DateTime, Local};
use serde::Deserialize;

const API: &str = "https://v6.bvg.transport.rest";

#[derive(Debug, PartialEq)]
pub struct Station {
    pub id: &'static str,
    pub name: &'static str,
}

pub const STATIONS: [Station; 6] = [
    Station {
        id: "900003201",
        name: "Berlin Hbf",
    },
    Station {
        id: "900058101",
        name: "Südkreuz",
    },
    Station {
        id: "900007102",
        name: "Gesundbrunnen",
    },
    Station {
        id: "900120005",
        name: "Ostbahnhof",
    },
    Station {
        id: "900029101",
        name: "Spandau",
    },
    Station {
        id: "900260009",
        name: "Flughafen BER",
    },
];

#[derive(Clone, Debug, PartialEq)]
pub struct Train {
    pub planned: DateTime<Local>,
    /// Minutes late.
    pub delay: i64,
    pub name: String,
    pub destination: String,
    pub platform: String,
    pub cancelled: bool,
}

impl Train {
    pub fn is_gone(&self, now: DateTime<Local>) -> bool {
        // Times are cut to the minute, so a train may leave at any moment within it.
        now - self.planned >= chrono::Duration::minutes(self.delay) + chrono::Duration::seconds(50)
    }
}

#[derive(Deserialize)]
struct RawBoard {
    departures: Vec<RawDeparture>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawDeparture {
    planned_when: Option<String>,
    delay: Option<i64>,
    platform: Option<String>,
    planned_platform: Option<String>,
    direction: Option<String>,
    line: Option<RawLine>,
    #[serde(default)]
    cancelled: bool,
}

#[derive(Deserialize)]
struct RawLine {
    name: Option<String>,
}

pub fn departures(station: &str) -> Result<Vec<Train>, String> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(15)))
        .user_agent("departure-board/1.0")
        .build()
        .into();
    let url = format!(
        "{API}/stops/{station}/departures?duration=180&results=60&remarks=false&language=de\
         &express=true&regional=true&suburban=false&subway=false&tram=false&bus=false&ferry=false"
    );
    agent
        .get(url)
        .call()
        .and_then(|mut response| response.body_mut().read_json())
        .map(trains)
        .map_err(|e| e.to_string())
}

fn trains(raw: RawBoard) -> Vec<Train> {
    let mut trains: Vec<_> = raw
        .departures
        .into_iter()
        .filter_map(|d| {
            let planned = DateTime::parse_from_rfc3339(&d.planned_when?).ok()?;
            // "1 D - G" is platform 1, sections D to G.
            let platform = d.platform.or(d.planned_platform).unwrap_or_default();
            Some(Train {
                planned: planned.with_timezone(&Local),
                delay: d.delay.unwrap_or(0).max(0) / 60,
                name: d.line?.name?,
                destination: destination(&d.direction?),
                platform: platform.split(' ').next().unwrap_or_default().to_owned(),
                cancelled: d.cancelled,
            })
        })
        .collect();
    trains.sort_by_key(|t| t.planned);
    trains
}

/// "S Südkreuz Bhf (Berlin)" is how the API says "Südkreuz".
fn destination(raw: &str) -> String {
    let mut name = raw.replace(" (Berlin)", "").replace(" Bhf", "");
    for (long, short) in [
        (", Hauptbahnhof", " Hbf"),
        (" Hauptbahnhof", " Hbf"),
        (", Bahnhof", ""),
        (" (Oder)", "/Oder"),
    ] {
        name = name.replace(long, short);
    }
    ["S+U ", "S ", "U "]
        .iter()
        .find_map(|prefix| name.strip_prefix(prefix))
        .unwrap_or(&name)
        .trim()
        .to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_delays_platforms_and_cancellations() {
        let raw = serde_json::from_str(
            r#"{"departures":[
              {"plannedWhen":"2026-12-16T21:37:00+01:00","delay":null,"platform":null,
               "plannedPlatform":"6","direction":"Hamburg-Altona","line":{"name":"ICE 502"},
               "cancelled":true},
              {"plannedWhen":"2026-12-16T20:29:00+01:00","delay":2100,"platform":"1 D - G",
               "plannedPlatform":"3","direction":"Nürnberg, Hauptbahnhof","line":{"name":"ICE 607"}},
              {"plannedWhen":null,"direction":"Nirgendwo","line":{"name":"X"}}]}"#,
        )
        .unwrap();
        let rows: Vec<_> = trains(raw)
            .into_iter()
            .map(|t| (t.name, t.destination, t.delay, t.platform, t.cancelled))
            .collect();
        let row = |name: &str, to: &str, delay, platform: &str, cancelled| {
            (name.into(), to.into(), delay, platform.into(), cancelled)
        };
        assert_eq!(
            rows,
            [
                row("ICE 607", "Nürnberg Hbf", 35, "1", false),
                row("ICE 502", "Hamburg-Altona", 0, "6", true),
            ]
        );
    }

    #[test]
    fn destinations_are_named_as_on_a_board() {
        for (raw, name) in [
            ("S Südkreuz Bhf (Berlin)", "Südkreuz"),
            ("Nauen, Bahnhof", "Nauen"),
            ("Frankfurt (Oder)", "Frankfurt/Oder"),
            ("S Potsdam Hauptbahnhof", "Potsdam Hbf"),
            ("Schwedt", "Schwedt"),
        ] {
            assert_eq!(destination(raw), name);
        }
    }

    #[test]
    fn a_late_train_stays_until_it_leaves() {
        let now = Local::now();
        let train = Train {
            planned: now - chrono::Duration::minutes(10),
            delay: 10,
            name: String::new(),
            destination: String::new(),
            platform: String::new(),
            cancelled: false,
        };
        assert!(!train.is_gone(now));
        assert!(train.is_gone(now + chrono::Duration::seconds(50)));
    }

    /// Talks to the real API: `cargo test -- --ignored`.
    #[test]
    #[ignore = "needs the network"]
    fn every_station_has_trains() {
        for station in &STATIONS {
            let trains = departures(station.id).unwrap();
            assert!(!trains.is_empty(), "no trains at {}", station.name);
        }
    }
}
