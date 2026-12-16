//! Offline weather postcards. The readings are illustrative, never fetched.
use crate::{board::Sheet, deck::Ink, pages::paint};

struct Weather {
    city: &'static str,
    condition: &'static str,
    celsius: i32,
    icon: [&'static str; 8],
}

const CARDS: [Weather; 4] = [
    Weather {
        city: "Lisbon",
        condition: "CLEAR SKY",
        celsius: 24,
        icon: [
            "......Y......",
            "..Y..OOO..Y..",
            "....OYYYO....",
            ".YY.OYYYO.YY.",
            "....OYYYO....",
            "..Y..OOO..Y..",
            "......Y......",
            ".............",
        ],
    },
    Weather {
        city: "Seattle",
        condition: "SHOWERS",
        celsius: 12,
        icon: [
            ".............",
            ".....WWW.....",
            "...WWWWWW....",
            "..WWWWWWWWW..",
            ".WWWWWWWWWWW.",
            "...B..B..B...",
            "..B..B..B....",
            "....B..B..B..",
        ],
    },
    Weather {
        city: "Sapporo",
        condition: "SNOW",
        celsius: -4,
        icon: [
            "......W......",
            "..W..WWW..W..",
            "...W..W..W...",
            "..WWWWWWWWW..",
            "...W..W..W...",
            "..W..WWW..W..",
            "......W......",
            ".............",
        ],
    },
    Weather {
        city: "Singapore",
        condition: "THUNDERSTORM",
        celsius: 29,
        icon: [
            ".....WWW.....",
            "...WWWWWWW...",
            "..WWWWWWWWW..",
            ".WWWWWWWWWWW.",
            ".....YY......",
            "....YYYY.....",
            "......Y......",
            ".....Y.......",
        ],
    },
];

#[derive(Default)]
pub struct Forecast {
    pub index: usize,
    pub fahrenheit: bool,
}
impl Forecast {
    pub fn browse(&mut self, step: isize) {
        self.index = (self.index as isize + step).rem_euclid(CARDS.len() as isize) as usize;
    }
    pub fn city(&self) -> &'static str {
        CARDS[self.index].city
    }
    pub fn sheet(&self) -> Sheet {
        let card = &CARDS[self.index];
        let mut sheet = Sheet::new();
        paint(&mut sheet, &card.icon, 1);
        sheet.text(&card.city.to_uppercase(), 16, 1, Ink::Yellow);
        let temp = if self.fahrenheit {
            format!("{:.0}°F", f64::from(card.celsius) * 1.8 + 32.)
        } else {
            format!("{}°C", card.celsius)
        };
        sheet.text(&temp, 16, 3, Ink::White);
        sheet.text(card.condition, 16, 5, Ink::White);
        sheet
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cards_wrap_and_convert() {
        let mut w = Forecast::default();
        w.browse(-2);
        assert!(w.sheet().row(3).contains("-4°C"));
        w.fahrenheit = true;
        assert!(w.sheet().row(3).contains("25°F"));
    }
}
