#!/bin/sh
# Makes a folder and a tar.gz of the game to hand to somebody with Linux.
#
#   packing/linux.sh [--planets] [--no-build]
#
# --planets    makes the ten ready planets as well, so that a first game begins in seconds. They
#              take a quarter of an hour and add about 2.6 GB.
# --no-build   takes the program as it was built last.
# Needs Rust, Python 3, and the headers of ALSA and D-Bus (libasound2-dev, libdbus-1-dev). Build on the oldest Linux that
# is to run it: the program asks for a C library no older than the one here.
# Everything lands in target/packed.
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
[ "$build" = no ] || cargo build --profile shipped --locked -p app
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
from="${CARGO_TARGET_DIR:-target}"
name="isolated-state-$version-linux-$(uname -m | sed s/x86_64/x64/)"
to="$from/packed/$name"
[ ! -e "$to" ] || { echo "There is a folder $to already. Move it away first: this script throws nothing away." >&2; exit 1; }
mkdir -p "$to"
cp "$from/shipped/isolated-state" packing/READ-ME.txt "$to/"
cat > "$to/isolated-state.desktop" <<'D'
[Desktop Entry]
Type=Application
Name=Isolated State
Comment=Three hundred years of economic history on a small planet
Exec=isolated-state
Categories=Game;Simulation;
D
python3 packing/licences.py "$to"
[ "$planets" = no ] || "$from/shipped/iso-run" ready --to "$to"
tar -C "$from/packed" -czf "$from/packed/$name.tar.gz" "$name"
echo "Packed: $from/packed/$name.tar.gz"
