//! The world clock uses IANA rules, including summer time and date changes.
use crate::{board::Sheet, pages};
use chrono::{DateTime, Local, Timelike};
use chrono_tz::{America, Asia, Australia, Europe, Tz};

pub const ZONES: [(&str, Option<Tz>); 7] = [
    ("Local time", None),
    ("New York", Some(America::New_York)),
    ("London", Some(Europe::London)),
    ("Berlin", Some(Europe::Berlin)),
    ("Mumbai", Some(Asia::Kolkata)),
    ("Tokyo", Some(Asia::Tokyo)),
    ("Sydney", Some(Australia::Sydney)),
];

#[derive(Default)]
pub struct Clock {
    pub index: usize,
    pub timer: Timer,
}

impl Clock {
    pub fn browse(&mut self, step: isize) {
        self.index = (self.index as isize + step).rem_euclid(ZONES.len() as isize + 1) as usize;
    }
    pub fn is_timer(&self) -> bool {
        self.index == ZONES.len()
    }
    pub fn name(&self) -> &'static str {
        ZONES.get(self.index).map_or("Countdown", |z| z.0)
    }
    pub fn sheet(&self, now: DateTime<Local>, elapsed: f64) -> Sheet {
        let Some((_, zone)) = ZONES.get(self.index) else {
            let time = self.timer.remaining(elapsed).ceil() as u32;
            return pages::digits(
                &format!("{:02}{:02}", time / 60, time % 60),
                if time == 0 {
                    "TIME IS UP"
                } else if self.timer.running() {
                    "COUNTDOWN"
                } else {
                    "READY"
                },
                "MIN SEC",
            );
        };
        let local = match zone {
            None => now.naive_local(),
            Some(tz) => now.with_timezone(tz).naive_local(),
        };
        pages::digits(
            &local.format("%H%M").to_string(),
            &local.format("%a %d %b").to_string().to_uppercase(),
            &format!("{:02}", local.second()),
        )
    }
}

pub struct Timer {
    minutes: u32,
    left: f64,
    started: Option<f64>,
}

impl Default for Timer {
    fn default() -> Self {
        Self {
            minutes: 5,
            left: 300.,
            started: None,
        }
    }
}

impl Timer {
    pub fn running(&self) -> bool {
        self.started.is_some()
    }
    pub fn remaining(&self, now: f64) -> f64 {
        (self.left - self.started.map_or(0., |start| now - start)).max(0.)
    }
    pub fn toggle(&mut self, now: f64) {
        if self.running() {
            self.left = self.remaining(now);
            self.started = None;
        } else {
            if self.left == 0. {
                self.reset(0);
            }
            self.started = Some(now)
        }
    }
    pub fn reset(&mut self, delta: i32) {
        self.minutes = self.minutes.saturating_add_signed(delta).clamp(1, 99);
        self.left = f64::from(self.minutes * 60);
        self.started = None;
    }
    pub fn update(&mut self, now: f64) {
        if self.running() && self.remaining(now) == 0. {
            self.toggle(now);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{TimeZone, Utc};
    #[test]
    fn countdown_pauses_and_restarts() {
        let mut t = Timer::default();
        t.toggle(5.);
        t.toggle(25.);
        assert_eq!(t.remaining(70.), 280.);
        t.toggle(80.);
        t.update(360.);
        assert!(!t.running());
        assert_eq!(t.remaining(370.), 0.);
        t.toggle(380.);
        assert_eq!(t.remaining(380.), 300.);
        t.reset(-8);
        assert_eq!(t.remaining(380.), 60.);
    }
    #[test]
    fn tokyo_crosses_midnight() {
        let now = Utc
            .with_ymd_and_hms(2026, 12, 16, 19, 0, 5)
            .unwrap()
            .with_timezone(&Local);
        let clock = Clock {
            index: 5,
            ..Default::default()
        };
        assert!(clock.sheet(now, 0.).row(7).contains("THU 17 DEC"))
    }
}
