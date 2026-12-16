#!/bin/sh
# Record the real board with Rune's virtual clock. Run journey.sh first for the hero.
set -eu
cd "$(dirname "$0")/.."
cargo build --locked
app="${CARGO_TARGET_DIR:-target}/debug/rune-flap"
dir=target/previews
mkdir -p "$dir" assets/demo

# Keep the controls visible while demonstrating a drag, thumbnail or transport.
cat >"$dir/playground.json" <<'JSON'
[
  {"t":0.1,"type":"down","x":780,"y":598},
  {"t":0.2,"type":"up","x":780,"y":598},
  {"t":0.45,"type":"down","x":343,"y":222},
  {"t":0.53,"type":"up","x":343,"y":222},
  {"t":0.65,"type":"type","text":"meet me in berlin","every":0.10},
  {"t":2.55,"type":"down","x":507,"y":598},
  {"t":2.63,"type":"up","x":507,"y":598},
  {"t":2.8,"type":"down","x":343,"y":346},
  {"t":3.05,"type":"move","x":491,"y":346},
  {"t":3.3,"type":"move","x":639,"y":346},
  {"t":3.55,"type":"move","x":787,"y":346},
  {"t":3.8,"type":"move","x":935,"y":346},
  {"t":3.9,"type":"up","x":935,"y":346}
]
JSON
cat >"$dir/music.json" <<'JSON'
[
  {"t":1,"type":"down","x":465,"y":599},
  {"t":1.08,"type":"up","x":465,"y":599}
]
JSON
cat >"$dir/gallery.json" <<'JSON'
[
  {"t":5.7,"type":"down","x":677,"y":599},
  {"t":5.8,"type":"up","x":677,"y":599}
]
JSON

record() {
    name=$1 scene=$2 duration=$3
    shift 3
    RUNE_CPU_FIRST=off "$app" --scene "$scene" --scale 1 --fps 30 --duration "$duration" \
        --video "$dir/$name.mp4" --crf 12 "$@"
}
gif() {
    name=$1 source=$2 start=$3 duration=$4 fps=$5 speed=$6
    ffmpeg -y -v error -ss "$start" -t "$duration" -i "$source" -filter_complex \
        "setpts=PTS/$speed,fps=$fps,scale=720:-2:flags=lanczos,split[a][b];[a]palettegen=max_colors=80[p];[b][p]paletteuse=dither=none:diff_mode=rectangle" \
        -loop 0 "assets/demo/$name.gif"
}

record playground text 9.5 --script "$dir/playground.json"
record music music 5.6 --script "$dir/music.json"
record gallery gallery 11.5 --script "$dir/gallery.json"
record clock clock 14
gif hero assets/journey.mp4 3.25 6.6 12 1.2
gif playground "$dir/playground.mp4" 0.4 9.1 12 1.8
gif music "$dir/music.mp4" 1.10 4.45 16 1
gif gallery "$dir/gallery.mp4" 4.95 6.5 12 1.4
gif clock "$dir/clock.mp4" 10.4 3.5 12 1
