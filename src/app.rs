//! Decides what the board shows, when it changes and when to fetch trains again.

use std::time::Duration;

use chrono::{DateTime, Local, TimeZone};
use rune::{Key, KeyEvent, Latest, Live, Tx, Waker, prefs::Prefs};
use serde::{Deserialize, Serialize};

use crate::board::{Board, Sheet};
use crate::deck::Leaf;
use crate::editor::Editor;
use crate::pages;
use crate::sample;
use crate::sound::Clatter;
use crate::trains::{self, STATIONS, Station, Train};

const REFRESH_SECONDS: f64 = 60.0;
const RETRY_SECONDS: f64 = 15.0;
const PICTURE_SECONDS: f64 = 20.0;
/// The board starts blank, so the first picture can be watched falling into place.
const START_SECONDS: f64 = 0.4;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Page {
    #[default]
    Trains,
    Clock,
    Text,
    Pictures,
}

impl Page {
    pub const ALL: [Self; 4] = [Self::Trains, Self::Clock, Self::Text, Self::Pictures];

    pub fn name(self) -> &'static str {
        match self {
            Self::Trains => "Abfahrt",
            Self::Clock => "Uhr",
            Self::Text => "Text",
            Self::Pictures => "Bilder",
        }
    }
}

pub struct State {
    pub board: Board,
    /// Pointer position in the window, 0..1: the lamp above the board follows it a little.
    pub pointer: Live<[f32; 2]>,
    pub page: Page,
    pub sound_on: bool,
    pub editor: Editor,
    /// The painted leaf the pointer puts on the board.
    pub brush: Option<Leaf>,

    clatter: Clatter,
    station: usize,
    trains: Vec<Train>,
    message: &'static str,
    request: Latest<(usize, Result<Vec<Train>, String>)>,
    picture: usize,

    clock: f64,
    next_fetch: f64,
    next_picture: f64,
    /// What the board is turning to.
    shown: Sheet,
    stroke: Option<(usize, usize)>,
    prefs: Prefs,
    /// When the sample timetable starts. `None` means live data.
    sample: Option<DateTime<Local>>,
}

impl State {
    pub fn new() -> Self {
        // `RUNE_FLAP_DEMO=1` shows the sample timetable, `=0` uses live data even in a headless run.
        let sample = match std::env::var("RUNE_FLAP_DEMO").as_deref() {
            Ok("0") => false,
            Ok(_) => true,
            Err(_) => rune::is_headless(),
        };
        if sample {
            Self::sample()
        } else {
            Self::with(Prefs::open("rune-flap"), None)
        }
    }

    /// A board that runs offline from a fixed moment, for previews, tests and footage.
    pub fn sample() -> Self {
        let start = Local
            .with_ymd_and_hms(2026, 12, 16, 10, 14, 48)
            .earliest()
            .expect("a valid time");
        Self::with(Prefs::memory(), Some(start))
    }

    fn with(prefs: Prefs, sample: Option<DateTime<Local>>) -> Self {
        let station = prefs.get::<usize>("station").unwrap_or(0);
        Self {
            board: Board::new(),
            pointer: Live::new([0.5, 0.3]),
            page: prefs.get("page").unwrap_or_default(),
            sound_on: prefs.get("sound").unwrap_or(true),
            editor: Editor::new(prefs.get("text")),
            brush: None,
            clatter: Clatter::new(),
            station: station.min(STATIONS.len() - 1),
            trains: Vec::new(),
            message: "Züge werden geladen",
            request: Latest::default(),
            picture: 0,
            clock: 0.0,
            next_fetch: 0.0,
            next_picture: PICTURE_SECONDS,
            shown: Sheet::new(),
            stroke: None,
            prefs,
            sample,
        }
    }

    pub fn setup(&mut self, waker: Waker) {
        self.request.set_waker(waker);
    }

    pub fn station(&self) -> &'static Station {
        &STATIONS[self.station]
    }

    fn now(&self) -> DateTime<Local> {
        match self.sample {
            Some(start) => start + chrono::Duration::milliseconds((self.clock * 1000.0) as i64),
            None => Local::now(),
        }
    }

    // --- Actions ---------------------------------------------------------------------------

    pub fn open(&mut self, page: Page) {
        self.page = page;
        self.brush = None;
        self.next_picture = self.clock + PICTURE_SECONDS;
        if page == Page::Text {
            self.editor.refresh();
        }
        let _ = self.prefs.set("page", &page);
    }

    pub fn toggle_sound(&mut self) {
        self.sound_on = !self.sound_on;
        let _ = self.prefs.set("sound", &self.sound_on);
    }

    /// The next or previous station or picture.
    pub fn browse(&mut self, step: isize) {
        let wrap = |i: usize, n: usize| (i as isize + step).rem_euclid(n as isize) as usize;
        match self.page {
            Page::Trains => {
                self.station = wrap(self.station, STATIONS.len());
                let _ = self.prefs.set("station", &self.station);
                self.trains.clear();
                self.message = "Züge werden geladen";
                self.next_fetch = self.clock;
            }
            Page::Pictures => {
                self.picture = wrap(self.picture, pages::PICTURE_COUNT);
                self.next_picture = self.clock + PICTURE_SECONDS;
            }
            Page::Clock | Page::Text => {}
        }
    }

    pub fn pick_brush(&mut self, leaf: Leaf) {
        self.brush = if self.brush == Some(leaf) {
            None
        } else {
            Some(leaf)
        };
    }

    pub fn clear(&mut self) {
        self.edit(Editor::clear);
    }

    pub fn center(&mut self) {
        self.edit(Editor::center);
    }

    pub fn paste(&mut self, text: &str) {
        if self.page != Page::Text {
            self.open(Page::Text);
        }
        self.edit(|editor| editor.paste(text));
    }

    fn edit(&mut self, change: impl FnOnce(&mut Editor)) {
        if self.page == Page::Text {
            change(&mut self.editor);
            let _ = self.prefs.set("text", &self.editor.save());
        }
    }

    /// The pointer goes down on a cell or moves on to another one while held.
    pub fn touch(&mut self, cell: (usize, usize), began: bool) {
        if self.page != Page::Text {
            return;
        }
        match self.brush {
            Some(leaf) => {
                let from = self.stroke.filter(|_| !began).unwrap_or(cell);
                self.edit(|editor| editor.paint(from, cell, leaf));
                self.stroke = Some(cell);
            }
            None if began => self.editor.place(cell),
            None => {}
        }
    }

    pub fn key(&mut self, event: &KeyEvent) -> bool {
        if self.page != Page::Text {
            match event.key {
                Key::Left => self.browse(-1),
                Key::Right => self.browse(1),
                _ => return false,
            }
            return true;
        }
        match &event.key {
            Key::Text(text) if !text.chars().any(char::is_control) => {
                self.edit(|editor| editor.type_text(text));
            }
            Key::Enter => self.edit(Editor::new_line),
            Key::Backspace | Key::Delete => self.edit(Editor::backspace),
            Key::Left => self.editor.step(-1, 0),
            Key::Right => self.editor.step(1, 0),
            Key::Up => self.editor.step(0, -1),
            Key::Down => self.editor.step(0, 1),
            Key::Escape if self.brush.is_some() => self.brush = None,
            _ => return false,
        }
        true
    }

    // --- Every frame -----------------------------------------------------------------------

    /// Turns the board towards its sheet and plans the next wake. Returns whether its text
    /// changed.
    pub fn poll(&mut self, clock: f64, tx: &mut Tx) -> bool {
        let dt = (clock - self.clock).clamp(0.0, 0.1) as f32;
        self.clock = clock;
        self.receive();

        let sheet = self.compose();
        let changed = sheet != self.shown;
        if changed {
            self.board.turn_to(&sheet, self.page != Page::Text);
            self.shown = sheet;
        }
        if let Some(landings) = self.board.step(dt)
            && self.sound_on
        {
            self.clatter.play(&landings, clock);
        }
        tx.wake_after(if self.board.is_still() {
            self.idle()
        } else {
            Duration::from_millis(8)
        });
        changed
    }

    /// How long nothing will happen by itself.
    fn idle(&mut self) -> Duration {
        let quiet = self.clatter.rest(self.clock);
        // The clock changes on the second.
        let ms = u64::from(self.now().timestamp_subsec_millis() % 1000);
        let second = Duration::from_millis(1002 - ms);
        match quiet {
            Some(left) => second.min(Duration::from_secs_f64(left + 0.01)),
            None => second,
        }
    }

    fn receive(&mut self) {
        if let Some((station, result)) = self.request.take()
            && station == self.station
        {
            self.take_trains(result);
        }
        if self.page == Page::Trains && self.clock >= self.next_fetch {
            self.fetch();
        }
        if self.page == Page::Pictures && self.clock >= self.next_picture {
            self.browse(1);
        }
    }

    fn fetch(&mut self) {
        self.next_fetch = self.clock + REFRESH_SECONDS;
        if let Some(start) = self.sample {
            self.take_trains(Ok(sample::departures(start, self.now())));
        } else {
            self.request.request(self.station, |station| {
                (station, trains::departures(STATIONS[station].id))
            });
        }
    }

    fn take_trains(&mut self, result: Result<Vec<Train>, String>) {
        match result {
            Ok(trains) => {
                self.trains = trains;
                self.message = "Keine Züge";
            }
            // Keep showing the last known trains; they still leave.
            Err(_) => {
                self.message = "Keine Verbindung";
                self.next_fetch = self.clock + RETRY_SECONDS;
            }
        }
    }

    fn compose(&self) -> Sheet {
        let now = self.now();
        if self.clock < START_SECONDS {
            return Sheet::new();
        }
        match self.page {
            Page::Trains if self.trains.iter().all(|t| t.is_gone(now)) => {
                pages::notice(self.station(), self.message, now)
            }
            Page::Trains => pages::departures(self.station(), &self.trains, now),
            Page::Clock => pages::clock(now),
            Page::Text => self.editor.sheet.clone(),
            Page::Pictures => pages::picture(self.picture),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(seconds: f64) -> State {
        let mut state = State::sample();
        go(&mut state, seconds);
        state
    }

    fn go(state: &mut State, seconds: f64) {
        state.clock = seconds;
        state.receive();
    }

    fn press(state: &mut State, key: Key) -> bool {
        let mods = Default::default();
        state.key(&KeyEvent { key, mods })
    }

    #[test]
    fn departed_trains_make_room() {
        let mut state = at(1.0);
        assert!(state.compose().row(1).starts_with("10:16 ICE1006"));
        go(&mut state, 240.0);
        assert!(state.compose().row(0).starts_with("10:18"));
        assert!(state.compose().row(1).starts_with("10:21 EC 177"));
    }

    #[test]
    fn arrows_change_the_station() {
        let mut state = at(1.0);
        assert!(press(&mut state, Key::Left));
        go(&mut state, 2.0);
        assert!(state.compose().row(0).contains("FLUGHAFEN BER"));
        press(&mut state, Key::Right);
        assert_eq!(state.station().name, "Berlin Hbf");
    }

    #[test]
    fn keys_write_only_on_the_text_page() {
        let mut state = at(1.0);
        assert!(!press(&mut state, Key::Text("a".into())));
        state.open(Page::Text);
        assert!(press(&mut state, Key::Text("a".into())));
        assert_eq!(state.compose().row(2).trim(), "A");
    }

    #[test]
    fn a_brush_paints_until_it_is_put_down() {
        let mut state = at(1.0);
        state.open(Page::Text);
        state.clear();
        let red = Leaf::new('🟥', Default::default());
        state.pick_brush(red);
        state.touch((1, 1), true);
        state.touch((4, 1), false);
        // A new stroke doesn't connect to the last one.
        state.touch((9, 1), true);
        assert_eq!(state.compose().row(1).trim(), "🟥🟥🟥🟥    🟥");
        press(&mut state, Key::Escape);
        assert_eq!(state.brush, None);
    }

    #[test]
    fn a_lost_connection_keeps_the_trains() {
        let mut state = at(1.0);
        state.take_trains(Err("offline".into()));
        assert!(state.compose().row(1).contains("HAMBURG"));
        state.trains.clear();
        assert!(state.compose().row(3).contains("KEINE VERBINDUNG"));
    }
}
