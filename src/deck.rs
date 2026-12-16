//! What is printed on the leaves. Every module on the board carries the same deck.

/// The leaves in the order they fall. A module can only turn forward, so going back one letter
/// takes it almost all the way round.
const DECK: &str = " ABCDEFGHIJKLMNOPQRSTUVWXYZÄÖÜ0123456789.,:-/'\"!?&+()°%€@#*⬜🟥🟧🟨🟩🟦🟪";

/// Painted leaves, for pictures.
pub const COLORS: [char; 7] = ['⬜', '🟥', '🟧', '🟨', '🟩', '🟦', '🟪'];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Ink {
    #[default]
    White,
    Yellow,
}

/// One side of the deck: a character and the colour it is printed in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Leaf {
    pub index: u8,
    pub ink: Ink,
}

impl Leaf {
    pub const BLANK: Self = Self {
        index: 0,
        ink: Ink::White,
    };

    /// The leaf for a character, or a blank one if the deck doesn't carry it.
    pub fn new(c: char, ink: Ink) -> Self {
        match DECK.chars().position(|d| d == c) {
            None | Some(0) => Self::BLANK,
            Some(i) if COLORS.contains(&c) => Self {
                index: i as u8,
                ink: Ink::White,
            },
            Some(i) => Self {
                index: i as u8,
                ink,
            },
        }
    }

    pub fn char(self) -> char {
        DECK.chars().nth(self.index as usize).unwrap_or(' ')
    }

    /// The leaf that falls next on the way to `target`.
    pub fn next(self, target: Self) -> Self {
        let here = self.char();
        // A module that only counts has a short deck: after the nine comes the zero.
        let next = if here == '9' && target.char().is_ascii_digit() {
            '0'
        } else {
            DECK.chars()
                .nth(self.index as usize + 1)
                .unwrap_or_default()
        };
        Self::new(next, target.ink)
    }
}

/// The leaves that carry lettering, starting with the blank one.
pub fn printed() -> impl Iterator<Item = char> {
    DECK.chars().take_while(|c| !COLORS.contains(c))
}

/// Rewrites text with the characters the deck carries.
pub fn fold(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars().flat_map(char::to_uppercase) {
        match c {
            'À'..='Ã' | 'Å' | 'Ā' | 'Ă' | 'Ą' => out.push('A'),
            'Æ' => out.push_str("AE"),
            'Ç' | 'Ć' | 'Č' => out.push('C'),
            'È'..='Ë' | 'Ę' | 'Ě' => out.push('E'),
            'Ì'..='Ï' | 'İ' => out.push('I'),
            'Ł' => out.push('L'),
            'Ñ' | 'Ń' | 'Ň' => out.push('N'),
            'Ò'..='Õ' | 'Ø' | 'Ő' => out.push('O'),
            'Œ' => out.push_str("OE"),
            'Ř' => out.push('R'),
            'Ś' | 'Š' | 'Ş' => out.push('S'),
            'Ù'..='Û' | 'Ů' | 'Ű' => out.push('U'),
            'Ý' => out.push('Y'),
            'Ź' | 'Ż' | 'Ž' => out.push('Z'),
            '–' | '—' | '−' | '_' => out.push('-'),
            '’' | '‘' | '´' | '`' => out.push('\''),
            '“' | '”' | '„' | '«' | '»' => out.push('"'),
            '…' => out.push_str("..."),
            '[' | '{' => out.push('('),
            ']' | '}' => out.push(')'),
            ';' => out.push(','),
            '\u{fe0f}' => {}
            c if c == '\n' || DECK.contains(c) => out.push(c),
            _ => out.push(' '),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn falls(from: char, to: char) -> usize {
        let (mut leaf, target) = (Leaf::new(from, Ink::White), Leaf::new(to, Ink::White));
        let mut falls = 0;
        while leaf != target {
            leaf = leaf.next(target);
            falls += 1;
            assert!(falls < 200, "{to} is never reached from {from}");
        }
        falls
    }

    #[test]
    fn modules_only_turn_forward() {
        assert_eq!(falls('A', 'B'), 1);
        assert_eq!(falls('B', 'A'), DECK.chars().count() - 1);
        assert_eq!(falls('🟪', ' '), 1);
    }

    #[test]
    fn digits_count_through_zero() {
        assert_eq!(falls('9', '0'), 1);
        assert_eq!(falls('9', '4'), 5);
        assert_eq!(falls('9', '.'), 1);
    }

    #[test]
    fn text_is_rewritten_for_the_deck() {
        assert_eq!(fold("Gießen, Przemyśl"), "GIESSEN, PRZEMYSL");
        assert_eq!(fold("„Grüße“ – Zoë…"), "\"GRÜSSE\" - ZOE...");
        assert_eq!(fold("🟥漢"), "🟥 ");
    }

    #[test]
    fn unknown_characters_are_blank() {
        assert_eq!(Leaf::new('漢', Ink::Yellow), Leaf::BLANK);
        assert_eq!(Leaf::new(' ', Ink::Yellow), Leaf::BLANK);
    }
}
