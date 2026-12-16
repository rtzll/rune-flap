//! One display engine for native and browser hosts.

#![deny(unsafe_op_in_unsafe_fn)]

mod app;
mod board;
mod clocks;
mod deck;
mod departures;
mod editor;
mod journey;
mod music;
mod pages;
mod sound;
mod weather;

mod view;

use app::{Page, State};
use rune::{App, AppSpec};
#[cfg(not(target_arch = "wasm32"))]
use rune::{Chrome, MenuItem};

#[cfg(not(target_arch = "wasm32"))]
const CHROME: Chrome = Chrome {
    full_size_content: true,
    traffic_lights: Some((16.0, 19.0)),
    drag_regions: true,
};

fn spec() -> AppSpec<State> {
    AppSpec {
        min_size: Some((view::SIZE.0 * 0.6, view::SIZE.1 * 0.6)),
        scenes: &[
            ("film", |s: &mut State| {
                s.cinema = true;
                s.open(Page::Journey)
            }),
            ("journey", |s: &mut State| s.open(Page::Journey)),
            ("clock", |s: &mut State| s.open(Page::Clock)),
            ("text", |s: &mut State| s.open(Page::Text)),
            ("music", |s: &mut State| s.open(Page::Music)),
            ("weather", |s: &mut State| s.open(Page::Weather)),
            ("gallery", |s: &mut State| s.open(Page::Pictures)),
        ],

        poll: Some(State::poll),
        on_key: Some(|state, event, _| state.key(event)),
        ..AppSpec::new("Fallblatt", view::SIZE, State::new, view::view)
    }
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn start() -> Result<(), wasm_bindgen::JsValue> {
    App::new(spec())
        .canvas_id("display")
        .try_run()
        .map_err(Into::into)
}

#[cfg(not(target_arch = "wasm32"))]
pub fn run() {
    #[cfg(debug_assertions)]
    if std::env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new("--journey-pcm")) {
        return sound::soundtrack().expect("write stereo soundtrack");
    }
    let spec = spec();
    let item = |title: &str, keys: &str, action| {
        MenuItem::new(title, action)
            .menu("Board")
            .key_equivalent(keys.parse().expect("a valid shortcut"))
    };
    App::new(spec)
        .chrome(CHROME)
        .aspect_ratio(view::SIZE)
        .wide_color(true)
        .menu_item(item("Departures", "cmd+1", |s, _| s.open(Page::Trains)))
        .menu_item(item("Clock", "cmd+2", |s, _| s.open(Page::Clock)))
        .menu_item(item("Playground", "cmd+3", |s, _| s.open(Page::Text)))
        .menu_item(item("Gallery", "cmd+4", |s, _| s.open(Page::Pictures)))
        .menu_item(item("Weather", "cmd+5", |s, _| s.open(Page::Weather)))
        .menu_item(item("Music", "cmd+6", |s, _| s.open(Page::Music)))
        .menu_item(item("The Journey", "cmd+7", |s, _| s.open(Page::Journey)))
        .menu_item(item("Center text", "cmd+e", |s, _| s.center()))
        .menu_item(item("Clear text", "cmd+k", |s, _| s.clear()))
        .menu_item(item("Toggle sound", "cmd+t", |s, _| s.toggle_sound()))
        .run();
}
