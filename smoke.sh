#!/bin/sh
# Does it work at all? Builds the program and runs the smoke tests, with a line for each that
# says whether it passed. A few minutes at the most once it is built. Nothing here asks how the
# economy fares. The same tests run under `cargo test --release`.
#
#   ./smoke.sh             all of them
#   ./smoke.sh picture     those with this word in their name
cd "$(dirname "$0")" || exit 1
into="${CARGO_TARGET_DIR:-target}"
mkdir -p "$into"
begun=$(date +%s)
if ! cargo build --release -p app >"$into/smoke-build.log" 2>&1; then
    echo "FAILED  the program does not build:"
    grep -A 12 '^error' "$into/smoke-build.log" | head -60
    exit 1
fi
printf 'passed  %5d s  the program builds\n' $(($(date +%s) - begun))
if [ -n "$1" ]; then exec "$into/release/iso-run" check --only "$1" 2>"$into/smoke.log"; fi
exec "$into/release/iso-run" check --all 2>"$into/smoke.log"
