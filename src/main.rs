//! A split-flap display as a native Mac app.

#![deny(unsafe_op_in_unsafe_fn)]

mod app;
mod board;
mod deck;
mod editor;
mod pages;
mod sample;
mod sound;
mod trains;
mod view;

use app::{Page, State};
use rune::{App, AppSpec, Chrome, MenuItem};

const CHROME: Chrome = Chrome {
    full_size_content: true,
    traffic_lights: Some((16.0, 19.0)),
    drag_regions: true,
};

fn main() {
    let spec = AppSpec {
        min_size: Some((view::SIZE.0 * 0.6, view::SIZE.1 * 0.6)),
        scenes: &[
            ("uhr", |s: &mut State| s.open(Page::Clock)),
            ("text", |s: &mut State| s.open(Page::Text)),
            ("bilder", |s: &mut State| s.open(Page::Pictures)),
        ],
        setup: Some(State::setup),
        poll: Some(State::poll),
        on_key: Some(|state, event, _| state.key(event)),
        ..AppSpec::new("Fallblatt", view::SIZE, State::new, view::view)
    };
    let item = |title: &str, keys: &str, action| {
        MenuItem::new(title, action)
            .menu("Tafel")
            .key_equivalent(keys.parse().expect("a valid shortcut"))
    };
    App::new(spec)
        .chrome(CHROME)
        .aspect_ratio(view::SIZE)
        .wide_color(true)
        .menu_item(item("Abfahrt", "cmd+1", |s, _| s.open(Page::Trains)))
        .menu_item(item("Uhr", "cmd+2", |s, _| s.open(Page::Clock)))
        .menu_item(item("Text", "cmd+3", |s, _| s.open(Page::Text)))
        .menu_item(item("Bilder", "cmd+4", |s, _| s.open(Page::Pictures)))
        .menu_item(item("Text zentrieren", "cmd+e", |s, _| s.center()))
        .menu_item(item("Text leeren", "cmd+k", |s, _| s.clear()))
        .menu_item(item("Ton ein oder aus", "cmd+t", |s, _| s.toggle_sound()))
        .run();
}
