#!/usr/bin/env bash
# Measures the client in a crowded made-up world. Usage: scripts/bench.sh [size=512] [out=<directory>] [other=options]
# The options are listed in game/tests/bench.gd. Without a screen it draws in software, inside xvfb: the times for the
# processor mean something then, those of "draw" only next to each other.
set -euo pipefail
cd "$(dirname "$0")/.."

out=$PWD/target/bench
args=()
for arg in "$@"; do
    case $arg in
        out=*) out=${arg#out=} ;;
        *=*) args+=("$arg") ;;
        *) echo "usage: scripts/bench.sh [size=512] [out=<directory>] [other=options]" >&2; exit 2 ;;
    esac
done
mkdir -p "$out"

# The library with the made-up world must not stay behind and end up in an export.
kept=$(mktemp -d)
cp -p game/bin/*hm_client.* "$kept/" 2>/dev/null || true
trap 'rm -f game/bin/*hm_client.*; cp -p "$kept"/* game/bin/ 2>/dev/null || true; rm -rf "$kept"' EXIT
scripts/build.sh --release --bench

godot=${GODOT:-godot}
"$godot" --headless --path game --import >/dev/null
screen=()
if [ "$(uname -s)" = Linux ] && [ -z "${DISPLAY:-}${WAYLAND_DISPLAY:-}" ]; then
    screen=(xvfb-run -a -s "-screen 0 1920x1080x24")
fi
# Every frame counts as a sixtieth of a second, however long it took, so that every run sees the same.
${screen[@]+"${screen[@]}"} "$godot" --path game --audio-driver Dummy --resolution 1920x1080 --fixed-fps 60 --disable-vsync \
    --script res://tests/bench.gd -- "out=$out" ${args[@]+"${args[@]}"} | grep -v '^$'
