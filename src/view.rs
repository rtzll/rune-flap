//! The board as a window: one shaded surface, with lettering and controls printed on the frame.

use std::sync::LazyLock;

use rune::{
    Color, Cx, El, ElementShader, Family, Phase, ShaderPending, ShaderSpec, TextStyle, el, row,
    text,
};

use crate::app::{Page, State};
use crate::board::{COLUMNS, ROWS};
use crate::deck::{self, COLORS, Ink, Leaf};

pub const SIZE: (f32, f32) = (1240.0, 590.0);
/// Window points around the modules at the default size.
const SIDE: f32 = 28.0;
const HEADER: f32 = 54.0;
const TOP: f32 = 66.0;
const BOTTOM: f32 = 26.0;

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
                .uniform_vec4([at.unit * s, cursor, 0.0, 0.0])
                .live_vec2(&state.pointer)
                .pending(ShaderPending::Hidden),
        );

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
}

/// Every printed character once, white on nothing. Only the shader sees it.
fn lettering(width: f32, height: f32) -> Vec<El> {
    let (w, h) = (width / SHEET_COLUMNS as f32, height / SHEET_ROWS as f32);
    let style = TextStyle::new(h * 0.58, 500.0)
        .family(Family::Named("Helvetica Neue"))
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
        .size(width, height - top)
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
        Page::Clock => ("Local time", ""),
        Page::Text if state.brush.is_some() => ("Paint", "Drag across the board"),
        Page::Text => ("Write", "Type or paste"),
        Page::Pictures => ("Gallery", "← →  Browse"),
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
    let mut bar = row()
        .key("header")
        .absolute(0.0, 0.0)
        .size(width, HEADER * u)
        // The traffic lights keep their size at every window size.
        .pl((SIDE * u).max(84.0))
        .pr(SIDE * u)
        .gap(18.0 * u)
        .items_center()
        .window_drag()
        .child(title);
    if state.page == Page::Text {
        bar = bar.child(palette(state.brush, u));
    }
    let pages = Page::ALL.map(|page| {
        button(page.name(), u, state.page == page)
            .role("tab")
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
    let paints = [
        0xe9e6dc, 0xc8261b, 0xe4761b, 0xf0bd1e, 0x3f9a45, 0x2a62b8, 0x7b479b, 0x0c0c0d,
    ];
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
