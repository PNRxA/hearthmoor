#!/usr/bin/env bash
# Has a hostile server on this computer flood the real game, without a screen, with every kind of message at 100 Mbit/s, and says how
# long the slowest frame took and what became of the memory. No frame should take over 2 seconds, and memory should not keep growing.
# All of it takes about 25 minutes, so nothing runs it by itself. Needs the library (scripts/build.sh --release) and imported assets.
#
#   scripts/flood.sh                          # everything, SECS=30 seconds each, JOBS=2 at a time
#   scripts/flood.sh "Units small" news       # some of it
set -euo pipefail
cd "$(dirname "$0")/.."
GODOT="${GODOT:-godot}"

cargo build --release -p hm-server --example hostile
hostile="${CARGO_TARGET_DIR:-target}/release/examples/hostile"
dir="$(mktemp -d)"
trap 'kill $(jobs -p) 2>/dev/null || true; rm -rf "$dir"' EXIT

# A process for each, as the game must not be the only one to suffer. Memory is in MB, at the start, halfway and at the end.
play() {
	local name="$1" at="$dir/${1// /_}" game server
	mkdir -p "$at/home"
	mkfifo "$at/stay"
	touch "$at/log"
	"$hostile" < "$at/stay" > "$at/address" 2> "$at/server" &
	server=$!
	exec 8> "$at/stay"
	until [ -s "$at/address" ]; do sleep 0.1; done
	XDG_DATA_HOME="$at/home" LILYPAD_SERVER=off timeout 400 "$GODOT" --headless --path game \
		--script res://tests/flood.gd -- "$(cat "$at/address")" "$name" "${SECS:-30}" > "$at/log" 2>&1 8>&- &
	game=$!
	until grep -q "flood: begins" "$at/log" || ! kill -0 "$game" 2>/dev/null; do sleep 0.2; done
	# `timeout` has the game as its child.
	local pid all=()
	pid="$(pgrep -P "$game" || true)"
	while kill -0 "$game" 2>/dev/null; do
		all+=("$(awk '/^VmRSS/ { print int($2 / 1024) }' "/proc/${pid:-0}/status" 2>/dev/null || true)")
		sleep 1
	done
	exec 8>&-
	wait "$server" || true
	local known=() m most=0
	for m in "${all[@]}"; do
		[ -z "$m" ] && continue
		known+=("$m")
		[ "$m" -gt "$most" ] && most="$m"
	done
	local n=${#known[@]}
	{
		echo "== $name: memory ${known[0]:-?}, ${known[$((n / 2))]:-?}, ${known[$((n > 3 ? n - 3 : 0))]:-?}, at most $most MB"
		grep "^flood: [^b]" "$at/log" | sed 's/^flood: /   /' || true
		grep -E "^hostile|panicked|a kind" "$at/server" | sed 's/^hostile: /   sent /' || true
		grep -E "^(SCRIPT )?ERROR|panicked" "$at/log" | sort | uniq -c | sort -rn | head -5 || true
	} > "$at/told"
	cat "$at/told"
	[ -z "${KEEP:-}" ] || cp "$at/log" "$KEEP/${name// /_}.log"
}

if [ $# -eq 0 ]; then
	mapfile -t floods < <("$hostile" --list)
else
	floods=("$@")
fi
for name in "${floods[@]}"; do
	while [ "$(jobs -rp | wc -l)" -ge "${JOBS:-2}" ]; do sleep 0.5; done
	play "$name" &
done
wait
