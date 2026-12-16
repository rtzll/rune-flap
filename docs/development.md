# Building and testing rune-flap

Use macOS, the Xcode Command Line Tools and Rust 1.99.1 or later. Run the commands from the repository root. The first build fetches the locked crates and the pinned Rune revision.

## Render without a window

Debug builds can draw to a file. They use a fixed start time and temporary preferences.

```sh
cargo run --locked -- --snap target/board.png --at 3.1 --scale 2
cargo run --locked -- --scene clock --snap target/clock.png --at 7
cargo run --locked -- --scene text --script scripts/text.json --video target/text.mp4 --duration 13
```

The default scene shows departures. Other scenes include `clock`, `text`, `gallery`, `weather`, `music`, `journey` and `film`. Video needs FFmpeg. Add `--help` to see every option.

## The Journey

Run `./scripts/journey.sh` on a Mac with Metal and FFmpeg. It renders a 1920 × 848 master at 60 fps to `target/film/journey.mp4` and refreshes the 30 fps web copy in `assets/journey.mp4`. Rebuild the site after changing the film.

The Demo tab and the headless film share [the same timeline](../src/journey.rs). The `journey` scene includes the controls. The `film` scene hides them for recording. The debug binary's `--journey-pcm` option replays the motors at 60 Hz and writes 48 kHz stereo float samples to standard output. The script combines these clicks and the silent video with FFmpeg.

## README previews

Run `./scripts/preview-gifs.sh` with FFmpeg and Metal to regenerate the five loops in `assets/demo/`. The opening clip comes from `assets/journey.mp4`. The others use Rune’s virtual clock and scripted input. If the film changed, run `./scripts/journey.sh` first.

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

## WebAssembly

Use the same pinned Rune revision as the native app. Install Python 3, gzip and the CLI version from the project lockfile.

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked --root target/tools
./scripts/web.sh
python3 -m http.server 4187 --bind 127.0.0.1 --directory target/site
```

Open [localhost](http://127.0.0.1:4187). Serve the complete output directory, including the snippets and fonts, over localhost or HTTPS. Serve `flap_bg.wasm.gz` as a regular gzip archive. The browser decompresses it and compiles the module as it streams in. The experimental browser target requires WebGPU for the custom shader. The site offers the film on unsupported devices. The interactive module is about 9 MB compressed. For a small screen, use landscape orientation.

Rust owns the board, view, input, click synthesis and timing. The page mounts a Rune canvas. A Web Audio adapter schedules the generated click bank after the first Sound or Play gesture. The browser starts muted on every load. Preferences stay in local storage.

## Cloudflare deployment

Cloudflare [Workers Builds](https://developers.cloudflare.com/workers/ci-cd/builds/) watches `main` through its GitHub integration. Every push to that branch runs the production build. Branch previews are disabled.

The Worker uses these settings in Cloudflare.

| Setting | Value |
| --- | --- |
| Root directory | `/` |
| Build command | `./scripts/build-cloudflare.sh` |
| Deploy command | `npx --yes wrangler@4.168.0 deploy` |

The [Linux build script](../scripts/build-cloudflare.sh) installs Rust and a checksum-verified wasm-bindgen CLI before calling the local web build. When updating wasm-bindgen in `Cargo.lock`, also update the CLI version and release checksum in the script. The [Workers Static Assets configuration](../wrangler.jsonc) publishes only `target/site`. Regenerate and commit `assets/journey.mp4` locally when the film changes.

### Manual deployment

Install Wrangler once with `npm install --prefix target/deploy-tools --no-save wrangler@4.168.0`. Use `target/deploy-tools/node_modules/.bin/wrangler whoami` to check the account.

For the first release, copy `wrangler.jsonc` to `wrangler.local.jsonc`. Set the Worker name and add a [custom domain](https://developers.cloudflare.com/workers/configuration/routing/custom-domains/) to the private copy. Keep the local file in sync when changing the shared settings. Git ignores the local file.

```sh
./scripts/web.sh
target/deploy-tools/node_modules/.bin/wrangler deploy --config wrangler.local.jsonc --dry-run
target/deploy-tools/node_modules/.bin/wrangler deploy --config wrangler.local.jsonc --strict
```

Open the deployed URL over HTTPS. Check that the board flips, the Demo tab starts the Berlin flight and Watch film opens the video.
