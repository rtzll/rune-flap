# Building and testing rune-flap

Use macOS, the Xcode Command Line Tools and Rust 1.99.1 or later. Run the commands from the repository root. The first build fetches the locked crates and the pinned Rune revision.

## Render without a window

Debug builds can draw to a file. They use a fixed start time and temporary preferences.

```sh
cargo run --locked -- --snap target/board.png --at 3.1 --scale 2
cargo run --locked -- --scene clock --snap target/clock.png --at 7
cargo run --locked -- --script scripts/text.json --video target/text.mp4 --duration 13
```

The scenes are `clock`, `text` and `gallery`. Video needs FFmpeg. Add `--help` to see every option.

## Checks

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

One additional test opens the sound output muted. Run it with `cargo test --locked -- --ignored`.

## Signing

`scripts/bundle.sh` signs ad hoc. To use a certificate from your keychain, name it in `RUNE_FLAP_SIGN_IDENTITY`.

## Code layout

- [app.rs](../src/app.rs) holds the state, handles input and schedules redraws.
- [pages.rs](../src/pages.rs) sets the clock and pictures in flaps. [editor.rs](../src/editor.rs) is the text page.
- [deck.rs](../src/deck.rs) is the stack of flaps and their order. [board.rs](../src/board.rs) turns them and packs their angles into a small texture.
- [flaps.wgsl](../src/flaps.wgsl) draws the board from that texture. [view.rs](../src/view.rs) adds the lettering and buttons.
- [sound.rs](../src/sound.rs) makes the clatter.
- [departures.rs](../src/departures.rs) cycles through fictional schedules.
