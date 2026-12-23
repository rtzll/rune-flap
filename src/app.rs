//! A self-contained display with a reproducible clock for footage.
use std::time::Duration;

use chrono::{DateTime, Local, TimeZone};
use rune::{Key, KeyEvent, Live, Tx, prefs::Prefs};

use crate::board::{Board, Sheet};
use crate::deck::Leaf;
use crate::departures::{TERMINALS, departures};
use crate::editor::Editor;
use crate::pages;
use crate::sound::Clatter;

#[cfg(target_arch = "wasm32")]
fn headless() -> bool {
    false
}
#[cfg(not(target_arch = "wasm32"))]
fn headless() -> bool {
    rune::is_headless()
}

const PICTURE_SECONDS: f64 = 20.0;
/// The board starts blank, so the first picture can be watched falling into place.
const START_SECONDS: f64 = 0.4;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Page {
    #[default]
    Trains,
    Clock,
    Text,
    Pictures,
    Weather,
    Music,
    Journey,
}

impl Page {
    pub const ALL: [Self; 7] = [
        Self::Trains,
        Self::Clock,
        Self::Text,
        Self::Pictures,
        Self::Weather,
        Self::Music,
        Self::Journey,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Trains => "Departures",
            Self::Clock => "Clock",
            Self::Text => "Playground",
            Self::Pictures => "Gallery",
            Self::Weather => "Weather",
            Self::Music => "Music",
            Self::Journey => "Demo",
        }
    }

    // Keep the original Serde variant names even when a tab's label changes.
    fn stored(self) -> &'static str {
        match self {
            Self::Trains => "Trains",
            Self::Clock => "Clock",
            Self::Text => "Text",
            Self::Pictures => "Pictures",
            Self::Weather => "Weather",
            Self::Music => "Music",
            Self::Journey => "Journey",
        }
    }

    fn restore(prefs: &Prefs) -> Self {
        let value = prefs.get::<String>("page");
        Self::ALL
            .into_iter()
            .find(|page| Some(page.stored()) == value.as_deref())
            .unwrap_or_default()
    }
}

pub struct State {
    pub board: Board,
    pub cinema: bool,
    pub journey: crate::journey::Journey,
    pub camera: Live<[f32; 4]>,
    /// Pointer position in the window, 0..1: the lamp above the board follows it a little.
    pub pointer: Live<[f32; 2]>,
    pub page: Page,
    pub sound_on: bool,
    pub editor: Editor,
    /// The painted leaf the pointer puts on the board.
    pub brush: Option<Leaf>,

    clatter: Clatter,
    impacts: crate::sound::Impacts,
    station: usize,
    pub picture: usize,
    pub slideshow: bool,
    pub previews: [rune::Pixels; pages::PICTURE_COUNT],
    pub music: crate::music::Music,
    pub weather: crate::weather::Forecast,
    pub clocks: crate::clocks::Clock,

    clock: f64,
    next_picture: f64,
    /// What the board is turning to.
    shown: Sheet,
    stroke: Option<(usize, usize)>,
    prefs: Prefs,
    sample: Option<DateTime<Local>>,
}

impl State {
    pub fn new() -> Self {
        if headless() {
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
            cinema: false,
            journey: Default::default(),
            camera: Live::new(crate::journey::WIDE),
            pointer: Live::new([0.5, 0.3]),
            page: Page::restore(&prefs),
            sound_on: !cfg!(target_arch = "wasm32") && prefs.get("sound").unwrap_or(true),
            editor: Editor::new(prefs.get("text")),
            brush: None,
            clatter: Clatter::new(),
            impacts: Default::default(),
            station: station % TERMINALS.len(),
            picture: 0,
            slideshow: true,
            previews: std::array::from_fn(pages::preview),
            music: Default::default(),
            weather: Default::default(),
            clocks: Default::default(),
            clock: 0.0,
            next_picture: PICTURE_SECONDS,
            shown: Sheet::new(),
            stroke: None,
            prefs,
            sample,
        }
    }

    pub fn terminal(&self) -> &'static str {
        TERMINALS[self.station].name
    }

    fn now(&self) -> DateTime<Local> {
        match self.sample {
            Some(start) => start + chrono::Duration::milliseconds((self.clock * 1000.0) as i64),
            None => Local::now(),
        }
    }

    // --- Actions ---------------------------------------------------------------------------

    pub fn open(&mut self, page: Page) {
        if page != Page::Music {
            self.music.step = None;
        }
        self.camera.set(crate::journey::WIDE);
        if page == Page::Journey {
            self.board = Board::new();
            self.shown = Sheet::new();
            self.journey = Default::default();
        }
        self.page = page;
        self.brush = None;
        self.next_picture = self.clock + PICTURE_SECONDS;
        if page == Page::Text {
            self.editor.refresh();
        }
        let _ = self.prefs.set("page", page.stored());
    }

    pub fn toggle_sound(&mut self) {
        self.sound_on = !self.sound_on;
        #[cfg(target_arch = "wasm32")]
        self.clatter.enable(self.sound_on);
        #[cfg(not(target_arch = "wasm32"))]
        let _ = self.prefs.set("sound", &self.sound_on);
    }

    /// The next or previous station or picture.
    pub fn browse(&mut self, step: isize) {
        let wrap = |i: usize, n: usize| (i as isize + step).rem_euclid(n as isize) as usize;
        match self.page {
            Page::Trains => self.select_terminal(wrap(self.station, TERMINALS.len())),
            Page::Pictures => self.select_picture(wrap(self.picture, pages::PICTURE_COUNT)),
            Page::Music => self.music.tempo(step.signum() as i32 * 5),
            Page::Weather => self.weather.browse(step),
            Page::Clock => self.clocks.browse(step),
            Page::Text | Page::Journey => {}
        }
    }
    pub fn select_terminal(&mut self, i: usize) {
        self.station = i;
        let _ = self.prefs.set("station", &i);
    }
    pub fn select_picture(&mut self, i: usize) {
        self.picture = i;
        self.next_picture = self.clock + PICTURE_SECONDS;
    }
    pub fn toggle_slideshow(&mut self) {
        self.slideshow = !self.slideshow;
        self.next_picture = self.clock + PICTURE_SECONDS;
    }
    pub fn toggle_timer(&mut self) {
        self.clocks.timer.toggle(self.clock)
    }

    pub fn toggle_journey(&mut self) {
        if self.journey.finished() {
            self.open(Page::Journey);
        } else {
            self.journey.paused = !self.journey.paused;
        }
    }

    pub fn play_music(&mut self) {
        if self.music.step.is_none() && !self.sound_on {
            self.toggle_sound();
        }
        self.music.toggle(self.clock);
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
        if self.page == Page::Music {
            self.music.touch(cell, began);
            return;
        }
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
            match &event.key {
                Key::Text(c) if c == " " && self.page == Page::Music => self.play_music(),
                Key::Text(c) if c == " " && self.page == Page::Journey => self.toggle_journey(),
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

    fn play_impacts(&mut self, mut hits: Vec<crate::board::Landing>, dt: f32) {
        self.impacts.group(&mut hits, self.clock - f64::from(dt));
        self.clatter.play(&hits, self.clock);
    }

    /// Turns the board towards its sheet and plans the next wake. Returns whether its text
    /// changed.
    pub fn poll(&mut self, clock: f64, tx: &mut Tx) -> bool {
        let dt = (clock - self.clock).clamp(0.0, 0.1) as f32;
        self.clock = clock;
        self.receive();

        if self.page == Page::Journey {
            if self.journey.paused || self.journey.finished() {
                tx.wake_after(self.idle());
                return false;
            }
            let previous = self.shown.clone();
            if let Some(hits) =
                self.journey
                    .advance(f64::from(dt), &mut self.board, &mut self.shown)
                && self.sound_on
                && !self.cinema
            {
                self.play_impacts(hits, dt);
            }
            self.camera.set(self.journey.camera());
            tx.wake_after(Duration::from_millis(8));
            return previous != self.shown || self.journey.finished();
        }
        let previous = self.music.step;
        let notes = self.music.tick(clock);
        if self.sound_on && !notes.is_empty() {
            self.clatter.play(&notes, clock);
        }
        let sheet = self.compose();
        let changed = sheet != self.shown;
        if changed {
            self.board
                .short_decks(self.page == Page::Clock, self.page == Page::Music);
            self.board
                .turn_to(&sheet, !matches!(self.page, Page::Text | Page::Music));
            self.shown = sheet;
        }
        if let Some(landings) = self.board.step(dt)
            && self.page != Page::Music
            && self.sound_on
        {
            self.play_impacts(landings, dt);
        }
        tx.wake_after(if self.board.is_still() && self.music.step.is_none() {
            self.idle()
        } else {
            Duration::from_millis(8)
        });
        changed || previous != self.music.step
    }

    /// How long nothing will happen by itself.
    fn idle(&mut self) -> Duration {
        let quiet = self.clatter.rest(self.clock);
        // The clock changes on the second.
        let ms = u64::from(self.now().timestamp_subsec_millis() % 1000);
        let second =
            if self.page == Page::Clock && self.clocks.timer.running() && self.clocks.is_timer() {
                let part = self.clocks.timer.remaining(self.clock).fract();
                Duration::from_secs_f64(if part == 0. { 1.0 } else { part } + 0.002)
            } else {
                Duration::from_millis(1002 - ms)
            };
        match quiet {
            Some(left) => second.min(Duration::from_secs_f64(left + 0.01)),
            None => second,
        }
    }

    fn receive(&mut self) {
        self.clocks.timer.update(self.clock);
        if self.page == Page::Pictures && self.slideshow && self.clock >= self.next_picture {
            self.browse(1);
        }
    }

    fn compose(&self) -> Sheet {
        let now = self.now();
        if self.clock < START_SECONDS {
            return Sheet::new();
        }
        match self.page {
            Page::Journey => self.shown.clone(),
            Page::Trains => departures(self.station, self.clock),
            Page::Clock => self.clocks.sheet(now, self.clock),
            Page::Weather => self.weather.sheet(),
            Page::Music => self.music.sheet(),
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
    fn page_preferences_stay_compatible_with_older_boards() {
        let mut state = State::sample();
        assert_eq!(state.page, Page::Trains);
        for page in Page::ALL {
            state.open(page);
            assert_eq!(Page::restore(&state.prefs), page);
        }
        for (saved, page) in [
            ("Pictures", Page::Pictures),
            ("Text", Page::Text),
            ("Journey", Page::Journey),
            ("unknown", Page::Trains),
        ] {
            state.prefs.set("page", saved).unwrap();
            assert_eq!(Page::restore(&state.prefs), page);
        }
        state.prefs.set("page", &3).unwrap();
        assert_eq!(Page::restore(&state.prefs), Page::Trains);
    }

    #[test]
    fn browse_terminals() {
        let mut state = at(1.);
        assert!(press(&mut state, Key::Left));
        assert!(state.compose().row(0).contains("TOKYO HANEDA"));
        press(&mut state, Key::Right);
        assert_eq!(state.terminal(), "London");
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
}
