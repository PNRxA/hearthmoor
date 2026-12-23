#!/usr/bin/env bash
# Starts the dedicated server, asks for its health and stops it the way the system would. Builds it first, unless SERVER
# names a program that is there already.
set -euo pipefail

program=${SERVER:-}
if [ -z "$program" ]; then
    target_dir=${CARGO_TARGET_DIR:-target}${TARGET:+/$TARGET}
    cargo build --release --locked ${TARGET:+--target "$TARGET"} -p hm-server --bin hearthmoor-server
    program=$target_dir/release/hearthmoor-server
    [ "${RUNNER_OS:-}" != Windows ] || program=$program.exe
fi

work=$(mktemp -d)
save=$work/saves/world.hearth
"$program" --bind 127.0.0.1:17777 --size 128 --ai-civs 2 --save "$save" >"$work/log" 2>&1 &
pid=$!
trap 'cat "$work/log"; kill -9 "$pid" 2>/dev/null || true' EXIT

for ((i = 0; ; i++)); do
    if health=$("$program" --bind 127.0.0.1:17777 --healthcheck 2>&1); then break; fi
    if [ "$i" -ge 60 ] || ! kill -0 "$pid"; then
        echo "error: the server does not answer: $health"
        exit 1
    fi
    sleep 1
done
echo "server: $health"

if [ "${RUNNER_OS:-}" = Windows ]; then
    # Git Bash can only end a Windows program the hard way, which proves nothing.
    echo "server: stopping it properly is not tested here"
    exit 0
fi
kill -TERM "$pid"
wait "$pid" || { echo "error: the server ended with status $?"; exit 1; }
[ -s "$save" ] || { echo "error: the server did not save"; exit 1; }
echo "server: saved $(wc -c <"$save") bytes on SIGTERM"
