# Building and testing rune-flap

Use macOS, the Xcode Command Line Tools and Rust 1.99.1 or later. Run the commands from the repository root. The first build fetches the locked crates and the pinned Rune revision.

## Run without the network

```sh
RUNE_FLAP_DEMO=1 cargo run --locked
```

This opens the board with a made-up timetable that starts at 10:14 on every launch. It is in [sample.rs](../src/sample.rs). A plain `cargo run` uses live data.

## Render without a window

Debug builds can draw to a file. They use the made-up timetable unless you set `RUNE_FLAP_DEMO=0`, and they make no sound.

```sh
cargo run --locked -- --snap target/board.png --at 3.1 --scale 2
cargo run --locked -- --scene uhr --snap target/clock.png --at 7
cargo run --locked -- --script scripts/text.json --video target/text.mp4 --duration 13
RUNE_FLAP_DEMO=0 cargo run --locked -- --snap target/live.png --at 12 --realtime
```

The scenes are `uhr`, `text` and `bilder`. Video needs FFmpeg. Add `--help` to see every option.

## Checks

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

Two more tests ask the real API about every station and open the sound output, muted. Run them with `cargo test --locked -- --ignored`.

## Signing

`scripts/bundle.sh` signs ad hoc. To use a certificate from your keychain, name it in `RUNE_FLAP_SIGN_IDENTITY`.

## Code layout

- [app.rs](../src/app.rs) holds the state, handles input and decides when to fetch and redraw.
- [pages.rs](../src/pages.rs) sets departures, clock and pictures in flaps. [editor.rs](../src/editor.rs) is the text page.
- [deck.rs](../src/deck.rs) is the stack of flaps and their order. [board.rs](../src/board.rs) turns them and packs their angles into a small texture.
- [flaps.wgsl](../src/flaps.wgsl) draws the board from that texture. [view.rs](../src/view.rs) adds the lettering and buttons.
- [sound.rs](../src/sound.rs) makes the clatter.
- [trains.rs](../src/trains.rs) talks to the API.
