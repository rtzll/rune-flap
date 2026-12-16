//! The board as a window: one shaded surface, with lettering and controls printed on the frame.

use std::sync::LazyLock;

use rune::{
    Color, Cx, El, ElementShader, Family, Phase, ShaderPending, ShaderSpec, TextStyle, el, row,
    text,
};

use crate::app::{Page, State};
use crate::board::{COLUMNS, ROWS};
use crate::deck::{self, COLORS, Ink, Leaf};

pub const SIZE: (f32, f32) = (1240.0, 632.0);
/// Window points around the modules at the default size.
const SIDE: f32 = 28.0;
const HEADER: f32 = 54.0;
const TOP: f32 = 66.0;
const BOTTOM: f32 = 68.0;

/// The lettering is set once, large, in a grid the shader cuts into leaves.
const SHEET_COLUMNS: usize = 16;
const SHEET_ROWS: usize = 4;

static FLAPS: LazyLock<ShaderSpec> = LazyLock::new(|| ShaderSpec::new(include_str!("flaps.wgsl")));

/// Where the modules sit. Each covers a whole number of device pixels, so all are equal.
#[derive(Clone, Copy)]
struct Layout {
    unit: f32,
    scale: f32,
    pitch: (f32, f32),
    origin: (f32, f32),
}

impl Layout {
    fn new((width, height): (f32, f32), scale: f32) -> Self {
        let unit = (width / SIZE.0).min(height / SIZE.1);
        let (w, h) = (width - 2.0 * SIDE * unit, height - (TOP + BOTTOM) * unit);
        let fit =
            |space: f32, n: usize| ((space / n as f32 * scale + 0.01).floor() / scale).max(1.0);
        let pitch = (fit(w, COLUMNS), fit(h, ROWS));
        let snap = |v: f32| (v * scale).round() / scale;
        Self {
            unit,
            scale,
            pitch,
            origin: (
                snap((width - pitch.0 * COLUMNS as f32) / 2.0),
                snap(TOP * unit + (h - pitch.1 * ROWS as f32) / 2.0),
            ),
        }
    }

    /// The module under a point of the window.
    fn cell(&self, x: f32, y: f32) -> Option<(usize, usize)> {
        let column = (x - self.origin.0) / self.pitch.0;
        let row = (y - self.origin.1) / self.pitch.1;
        let inside = (0.0..COLUMNS as f32).contains(&column) && (0.0..ROWS as f32).contains(&row);
        inside.then_some((column as usize, row as usize))
    }
}

pub fn view(state: &State, cx: &mut Cx<State>) -> El {
    // A clicked button must not take the space bar away from the text page.
    cx.keyboard_focus_only();
    let (width, height) = cx.window_size();
    let at = Layout::new((width, height), cx.env().scale);
    let s = at.scale;
    let cursor = match (state.page, state.brush) {
        (Page::Text, None) => (state.editor.cursor.1 * COLUMNS + state.editor.cursor.0) as f32,
        _ => -1.0,
    };

    let board = el()
        .key("board")
        .role("image")
        .label(state.board.read())
        .absolute(0.0, 0.0)
        .size(width, height)
        .children(lettering(width, height))
        .shader(
            ElementShader::new(&*FLAPS)
                .texture(&state.board.state)
                .uniform_vec4([
                    at.origin.0 * s,
                    at.origin.1 * s,
                    at.pitch.0 * s,
                    at.pitch.1 * s,
                ])
                .uniform_vec4([
                    at.unit * s,
                    cursor,
                    state.music.step.map_or(-1., |i| i as f32),
                    0.0,
                ])
                .live_vec4(&state.camera)
                .live_vec2(&state.pointer)
                .pending(ShaderPending::Hidden),
        );

    if state.cinema {
        return el().w_full().h_full().child(board);
    }
    el().w_full()
        .h_full()
        .fill(Color::srgb(0x17181a))
        .on_pointer_move_local(move |s: &mut State, p, tx| {
            s.pointer.set([
                (p.x / width).clamp(0.0, 1.0),
                (p.y / height).clamp(0.0, 1.0),
            ]);
            tx.live_only();
        })
        .on_paste(|s: &mut State, text, _| s.paste(text))
        .child(board)
        .child(touch_area(at, width, height))
        .child(header(state, at.unit, width))
        .child(controls(state, at.unit, width, height))
}

/// Every printed character once, white on nothing. Only the shader sees it.
fn lettering(width: f32, height: f32) -> Vec<El> {
    let (w, h) = (width / SHEET_COLUMNS as f32, height / SHEET_ROWS as f32);
    let style = TextStyle::new(h * 0.58, 500.0)
        .family(Family::Named(if cfg!(target_arch = "wasm32") {
            "Inter"
        } else {
            "Helvetica Neue"
        }))
        .lh(h);
    deck::printed()
        .enumerate()
        .skip(1)
        .map(|(i, c)| {
            el().absolute(
                (i % SHEET_COLUMNS) as f32 * w,
                (i / SHEET_COLUMNS) as f32 * h,
            )
            .size(w, h)
            .center()
            .child(text(c.to_string()).font(style).color(Color::srgb(0xffffff)))
        })
        .collect()
}

fn touch_area(at: Layout, width: f32, height: f32) -> El {
    let top = HEADER * at.unit;
    el().key("touch")
        .absolute(0.0, top)
        .size(width, height - top - BOTTOM * at.unit)
        .on_drag(move |s: &mut State, drag, _| {
            if let Some(cell) = at.cell(drag.x, drag.y + top)
                && drag.phase != Phase::Up
            {
                s.touch(cell, drag.phase == Phase::Down);
            }
        })
}

fn header(state: &State, u: f32, width: f32) -> El {
    let (title, hint) = match state.page {
        Page::Trains => (state.terminal(), "← →  Sample schedule"),
        Page::Clock => (state.clocks.name(), ""),
        Page::Text if state.brush.is_some() => ("Paint", "Drag across the board"),
        Page::Text => ("Write", "Type or paste"),
        Page::Pictures => (crate::pages::NAMES[state.picture], "← →  Browse"),
        Page::Journey => ("The Journey", "London to Berlin"),
        Page::Music => ("Sequencer", "Drag to draw beats"),
        Page::Weather => (state.weather.city(), "← →  Sample weather"),
    };
    let title = row()
        .key("title")
        .grow(1.0)
        .shrink()
        .items_baseline()
        .gap(12.0 * u)
        .child(
            text(title)
                .font(TextStyle::new(21.0 * u, 600.0).tracking(-0.1 * u))
                .color(Color::srgb(0xf0efea))
                .truncate()
                .shrink(),
        )
        .child(
            text(hint)
                .font(TextStyle::new(12.5 * u, 450.0))
                .color(Color::srgb(0xa3a39f)),
        );
    let bar = row()
        .key("header")
        .absolute(0.0, 0.0)
        .size(width, HEADER * u)
        // The traffic lights keep their size at every window size.
        .pl(if cfg!(target_arch = "wasm32") {
            SIDE * u
        } else {
            (SIDE * u).max(84.0)
        })
        .pr(SIDE * u)
        .gap(18.0 * u)
        .items_center()
        .window_drag()
        .child(title);
    let pages = Page::ALL.map(|page| {
        button(page.name(), u, state.page == page)
            .role("tab")
            .focus_selected(state.page == page)
            .on_press(move |s: &mut State| s.open(page))
    });
    bar.child(row().gap(6.0 * u).children(pages)).child(
        button("Sound", u, state.sound_on)
            .role("switch")
            .checked(state.sound_on)
            .on_press(State::toggle_sound),
    )
}

/// The painted leaves and a blank one to wipe with.
fn palette(brush: Option<Leaf>, u: f32) -> El {
    let paints = crate::pages::PAINTS;
    let names = [
        "White", "Red", "Orange", "Yellow", "Green", "Blue", "Purple", "Erase",
    ];
    let leaves = COLORS.into_iter().chain([' ']);
    let chips = leaves.zip(paints).zip(names).map(|((c, paint), name)| {
        let leaf = Leaf::new(c, Ink::White);
        let on = brush == Some(leaf);
        el().key(name)
            .role("radio")
            .label(name)
            .checked(on)
            .focusable(true)
            .size(17.0 * u, 25.0 * u)
            .radius(2.5 * u)
            .fill(Color::srgb(paint))
            .border(
                if on { 2.0 } else { 1.0 } * u,
                Color::srgb(0xffffff).alpha(if on { 0.95 } else { 0.16 }),
            )
            .on_press(move |s: &mut State| s.pick_brush(leaf))
    });
    row().gap(5.0 * u).children(chips)
}

fn button(label: &'static str, u: f32, on: bool) -> El {
    let (fill, hover, ink) = if on {
        (0xf0c030, 0xf6cc4a, 0x17181a)
    } else {
        (0x2c2d30, 0x3b3c40, 0xdcdbd6)
    };
    el().key(label)
        .label(label)
        .focusable(true)
        .h(26.0 * u)
        .px(12.0 * u)
        .radius(4.0 * u)
        .center()
        .fill(Color::srgb(fill))
        .hover_fill(Color::srgb(hover))
        .child(
            text(label)
                .font(TextStyle::new(12.5 * u, 600.0))
                .color(Color::srgb(ink)),
        )
}
/// Keep the moving flaps clear. Each mode gets one strip of contextual controls.
fn controls(state: &State, u: f32, width: f32, height: f32) -> El {
    let strip = row()
        .key("controls")
        .absolute(0., height - BOTTOM * u)
        .size(width, BOTTOM * u)
        .center()
        .gap(9. * u);
    let prev = || button("←", u, false).on_press(|s: &mut State| s.browse(-1));
    let next = || button("→", u, false).on_press(|s: &mut State| s.browse(1));
    match state.page {
        Page::Trains => strip.children(crate::departures::TERMINALS.iter().enumerate().map(
            |(i, t)| {
                button(t.name, u, t.name == state.terminal())
                    .on_press(move |s: &mut State| s.select_terminal(i))
            },
        )),
        Page::Clock => {
            let clock = &state.clocks;
            let mut strip = strip
                .children(crate::clocks::ZONES.iter().enumerate().map(|(i, z)| {
                    button(z.0, u, i == clock.index)
                        .on_press(move |s: &mut State| s.clocks.index = i)
                }))
                .child(
                    button("Countdown", u, clock.is_timer())
                        .on_press(|s: &mut State| s.clocks.index = crate::clocks::ZONES.len()),
                );
            if clock.is_timer() {
                strip = strip
                    .child(
                        button("-1 min", u, false)
                            .on_press(|s: &mut State| s.clocks.timer.reset(-1)),
                    )
                    .child(
                        button(
                            if clock.timer.running() {
                                "Pause"
                            } else {
                                "Start"
                            },
                            u,
                            false,
                        )
                        .on_press(State::toggle_timer),
                    )
                    .child(
                        button("Reset", u, false).on_press(|s: &mut State| s.clocks.timer.reset(0)),
                    )
                    .child(
                        button("+1 min", u, false)
                            .on_press(|s: &mut State| s.clocks.timer.reset(1)),
                    );
            }
            strip
        }
        Page::Text => strip
            .child(palette(state.brush, u))
            .child(
                button("Type", u, state.brush.is_none()).on_press(|s: &mut State| s.brush = None),
            )
            .child(button("Center", u, false).on_press(State::center))
            .child(button("Clear", u, false).on_press(State::clear)),
        Page::Pictures => strip
            .child(prev())
            .children(crate::pages::NAMES.iter().enumerate().map(|(i, &name)| {
                el().key(name)
                    .role("button")
                    .label(name)
                    .focusable(true)
                    .size(95. * u, 36. * u)
                    .radius(4. * u)
                    .border(
                        2. * u,
                        Color::srgb(if state.picture == i {
                            0xf0c030
                        } else {
                            0x3c3e40
                        }),
                    )
                    .center()
                    .child(
                        el().size(86. * u, 27. * u)
                            .pixels(&state.previews[i])
                            .image_filter(rune::ImageFilter::Nearest),
                    )
                    .on_press(move |s: &mut State| s.select_picture(i))
            }))
            .child(next())
            .child(
                button("Slideshow", u, state.slideshow)
                    .on_press(|s: &mut State| s.toggle_slideshow()),
            ),
        Page::Journey => {
            let play = if state.journey.finished() {
                "Replay"
            } else if state.journey.paused {
                "Resume"
            } else {
                "Pause"
            };
            let strip = strip.child(button(play, u, true).on_press(State::toggle_journey));
            if state.journey.finished() {
                strip
            } else {
                strip.child(
                    button("Restart", u, false).on_press(|s: &mut State| s.open(Page::Journey)),
                )
            }
        }
        Page::Music => strip
            .child(
                button(
                    if state.music.step.is_some() {
                        "Stop"
                    } else {
                        "Play"
                    },
                    u,
                    state.music.step.is_some(),
                )
                .on_press(State::play_music),
            )
            .child(prev())
            .child(
                text(format!("{} BPM", state.music.bpm))
                    .font(TextStyle::new(14. * u, 600.))
                    .color(Color::srgb(0xe9e6dc)),
            )
            .child(next())
            .child(button("Clear", u, false).on_press(|s: &mut State| s.music.pattern = [0; ROWS]))
            .child(button("Preset", u, false).on_press(|s: &mut State| {
                s.music.pattern = crate::music::Music::default().pattern
            })),
        Page::Weather => strip
            .child(prev())
            .child(
                button("°C", u, !state.weather.fahrenheit)
                    .on_press(|s: &mut State| s.weather.fahrenheit = false),
            )
            .child(
                button("°F", u, state.weather.fahrenheit)
                    .on_press(|s: &mut State| s.weather.fahrenheit = true),
            )
            .child(next()),
    }
}
