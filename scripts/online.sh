#!/usr/bin/env bash
# Plays a real online session: two games without a screen, one hosting and one joining with its code, through a Lilypad server on
# this computer. There is an old one as well, which cannot hide the addresses of guests. Nothing goes over the internet.
# Needs the library (scripts/build.sh) and imported assets.
#
#   scripts/online.sh
set -euo pipefail
cd "$(dirname "$0")/.."
GODOT="${GODOT:-godot}"

cargo build --release -p hm-server --example lilypad
lilypad="${CARGO_TARGET_DIR:-target}/release/examples/lilypad"
dir="$(mktemp -d)"
pids=()
cleanup() {
	exec 9>&- || true
	for pid in "${pids[@]}"; do kill "$pid" 2>/dev/null || true; done
	rm -rf "$dir"
}
trap cleanup EXIT

# It stops when its input ends, so also if this script is killed.
mkfifo "$dir/stay"
"$lilypad" < "$dir/stay" > "$dir/address" &
pids+=($!)
"$lilypad" old < "$dir/stay" > "$dir/old_address" &
pids+=($!)
exec 9> "$dir/stay"
for _ in $(seq 100); do
	[ -s "$dir/address" ] && [ -s "$dir/old_address" ] && break
	sleep 0.1
done
LILYPAD_SERVER="$(cat "$dir/address")"
export LILYPAD_SERVER
echo "Lilypad server: $LILYPAD_SERVER"

# Two players on two computers, as far as the games can tell.
play() {
	mkdir -p "$dir/$1"
	XDG_DATA_HOME="$dir/$1" timeout 300 "$GODOT" --headless --path game --script res://tests/online.gd -- "$1" "$dir" 2>&1 9>&- | sed "s/^/$1: /"
}
play host &
host=$!
pids+=("$host")
play guest || failed=1
wait "$host" || failed=1
exit "${failed:-0}"
