#!/bin/sh
# Render the same story as Demo at 60 fps, with a sample-timed stereo mix.
set -eu
cd "$(dirname "$0")/.."
cargo build --locked
app="${CARGO_TARGET_DIR:-target}/debug/rune-flap"
dir=target/film
mkdir -p "$dir"
"$app" --journey-pcm > "$dir/impacts.f32"
# Derive the frame count from the score (48 kHz, stereo, 32-bit samples).
frames=$(( $(wc -c < "$dir/impacts.f32") / (48000 * 2 * 4 / 60) ))
RUNE_CPU_FIRST=off "$app" --scene film --fps 60 --frames "$frames" --scale 2 \
    --video "$dir/board.mp4" --crf 15
ffmpeg -v error -y -i "$dir/board.mp4" -f f32le -ar 48000 -ac 2 -i "$dir/impacts.f32" \
    -vf "crop=2480:1096:0:84,scale=1920:848:flags=lanczos" \
    -c:v libx264 -preset fast -crf 18 -pix_fmt yuv420p -c:a aac -b:a 192k \
    -movflags +faststart -shortest "$dir/journey.mp4"
# Keep a smaller, on-demand copy for browsers that cannot run the shader.
ffmpeg -v error -y -i "$dir/journey.mp4" -vf "fps=30,scale=1280:-2:flags=lanczos" \
    -c:v libx264 -preset medium -crf 21 -pix_fmt yuv420p -c:a copy \
    -movflags +faststart assets/journey.mp4
echo "Rendered $dir/journey.mp4 and assets/journey.mp4"
