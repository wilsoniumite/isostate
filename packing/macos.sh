#!/bin/sh
# Makes an app and a zip of the game to hand to somebody with a Mac.
#
#   packing/macos.sh [--planets] [--no-build]
#
# --planets    makes the ten ready planets as well, so that a first game begins in seconds. They
#              take a quarter of an hour and add about 2.6 GB.
# --no-build   takes the program as it was built last, for this kind of Mac alone.
# Needs Rust with both targets (rustup target add aarch64-apple-darwin x86_64-apple-darwin) and
# Python 3. Everything lands in target/packed. The app is not signed: that takes an account with
# Apple, and READ-ME.txt says how to open it all the same.
set -eu
cd "$(dirname "$0")/.."
planets=no; build=yes
for word in "$@"; do
    case "$word" in
        --planets) planets=yes ;;
        --no-build) build=no ;;
        *) echo "nobody knows what to do with $word" >&2; exit 2 ;;
    esac
done
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
from="${CARGO_TARGET_DIR:-target}"
name="isolated-state-$version-macos"
to="$from/packed/$name"
[ ! -e "$to" ] || { echo "There is a folder $to already. Move it away first: this script throws nothing away." >&2; exit 1; }
app="$to/Isolated State.app/Contents"
mkdir -p "$app/MacOS" "$app/Resources"
if [ "$build" = yes ]; then
    # One program for both kinds of Mac.
    # GitHub lends three processors for it, and to build it twice as one whole takes them hours. It runs a twelfth slower so.
    export CARGO_PROFILE_SHIPPED_LTO=false CARGO_PROFILE_SHIPPED_CODEGEN_UNITS=16
    for target in aarch64-apple-darwin x86_64-apple-darwin; do cargo build --profile shipped --locked -p app --target "$target"; done
    for bin in isolated-state iso-run; do
        lipo -create -output "$from/packed/$bin" "$from/aarch64-apple-darwin/shipped/$bin" "$from/x86_64-apple-darwin/shipped/$bin"
    done
else
    cp "$from/shipped/isolated-state" "$from/shipped/iso-run" "$from/packed/"
fi
cp "$from/packed/isolated-state" "$app/MacOS/isolated-state"
chmod +x "$app/MacOS/isolated-state"
cat > "$app/Info.plist" <<P
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleName</key><string>Isolated State</string>
<key>CFBundleDisplayName</key><string>Isolated State</string>
<key>CFBundleIdentifier</key><string>org.isolatedstate.game</string>
<key>CFBundleExecutable</key><string>isolated-state</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleShortVersionString</key><string>$version</string>
<key>CFBundleVersion</key><string>$version</string>
<key>LSMinimumSystemVersion</key><string>11.0</string>
<key>LSApplicationCategoryType</key><string>public.app-category.simulation-games</string>
<key>NSHighResolutionCapable</key><true/>
</dict></plist>
P
cp packing/READ-ME.txt "$to/"
python3 packing/licences.py "$to" aarch64-apple-darwin
cp "$to/LICENCES.txt" "$to/CREDITS.txt" "$app/Resources/"
[ "$planets" = no ] || "$from/packed/iso-run" ready --to "$app/Resources"
# So that the system takes it for one whole app. This is no signature of anybody's.
codesign --force --deep --sign - "$to/Isolated State.app"
ditto -c -k --keepParent "$to" "$from/packed/$name.zip"
echo "Packed: $from/packed/$name.zip"
