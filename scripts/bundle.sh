#!/bin/sh
# Builds and signs target/Fallblatt.app.
set -eu
cd "$(dirname "$0")/.."
# "-" signs ad hoc. Name a certificate from your keychain to use that instead.
identity=${RUNE_FLAP_SIGN_IDENTITY:--}
bundle=target/Fallblatt.app

cargo build --release --locked

# Build next to the old bundle, so a failed signature leaves that one untouched.
stage=$(mktemp -d target/.fallblatt.XXXXXX)
trap 'rm -rf "$stage"' EXIT
candidate="$stage/Fallblatt.app"
contents="$candidate/Contents"
icons="$stage/AppIcon.iconset"
mkdir -p "$contents/MacOS" "$contents/Resources" "$icons"
cp "${CARGO_TARGET_DIR:-target}/release/rune-flap" "$contents/MacOS/Fallblatt"
cp assets/Info.plist "$contents/Info.plist"
for size in 16 32 128 256 512; do
    double=$((size * 2))
    sips -z "$size" "$size" assets/AppIcon.png --out "$icons/icon_${size}x${size}.png" >/dev/null
    sips -z "$double" "$double" assets/AppIcon.png --out "$icons/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns "$icons" -o "$contents/Resources/AppIcon.icns"
codesign --force --sign "$identity" "$candidate"
codesign --verify --strict "$candidate"

rm -rf "$bundle"
mv "$candidate" "$bundle"
echo "Built $PWD/$bundle"
