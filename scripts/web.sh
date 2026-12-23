#!/bin/sh
# Produce a self-contained static site. Keep wasm-bindgen matched to the lockfile.
set -eu
cd "$(dirname "$0")/.."
export PATH="$PWD/target/tools/bin:$PATH"
version=$(awk '/^name = "wasm-bindgen"$/ {getline; gsub(/"/,"",$3); print $3; exit}' Cargo.lock)
if [ "$(wasm-bindgen --version 2>/dev/null || true)" != "wasm-bindgen $version" ]; then
    echo "Install the local CLI with cargo install wasm-bindgen-cli --version $version --locked --root target/tools" >&2
    exit 1
fi
# Keep the builder's home directory out of embedded Rust diagnostics.
export RUSTFLAGS="${RUSTFLAGS:-} --remap-path-prefix=$HOME=~"
cargo build --lib --locked --profile web --target wasm32-unknown-unknown --target-dir target/wasm
out=target/site
mkdir -p "$out"
wasm-bindgen --target web --no-typescript --remove-name-section --out-dir "$out" --out-name flap \
    target/wasm/wasm32-unknown-unknown/web/rune_flap.wasm
# Ship the module compressed to fit static hosts with a per-file size limit.
gzip -nf -9 "$out/flap_bg.wasm"
cp web/index.html web/flap.svg assets/board.png assets/social.jpg assets/journey.mp4 "$out/"
# Rune requests its extended character sets after drawing the first frame.
fonts=$(cargo metadata --locked --format-version 1 --filter-platform wasm32-unknown-unknown | python3 -c '
import json,sys,pathlib
print(next(pathlib.Path(p["manifest_path"]).parent / "assets"
           for p in json.load(sys.stdin)["packages"] if p["name"]=="rune-text-fonts"))')
cp "$fonts"/web/Inter-*.ttf "$fonts"/*-LICENSE.txt "$out/"
echo "Serve $out on localhost or HTTPS"
