#!/usr/bin/env bash
# Runs one check of the game on this machine through run.sh, so that its result can be read in annotations.
# Usage: check.sh tests [more arguments for cargo] | server | import | smoke | ui | pad | draw | export | exported
# Shared by the workflows for Windows and the Mac. All but the first two need GODOT, set by the setup-godot action.
#   TARGET    build and test for this Rust target (tests, server)
#   PLATFORM  windows or macos (export, exported)
#   DRIVER    Godot's rendering driver (draw, which leaves its pictures in pictures/)
# See server.sh for how to test a server that is built already. Works with the bash 3.2 of macOS and with Git Bash.
set -eo pipefail
cd "$(dirname "$0")/../.."

broken='SCRIPT ERROR|SHADER ERROR|Parse Error|Failed to load'
run() { exec bash .github/scripts/run.sh "$@"; }
# Our test scripts begin the lines worth showing with their own name.
script() { # name, title
    run -t 10 -f "$broken" -n "^$1" "$2" "$GODOT" --headless --path game --script "res://tests/$1.gd"
}

check=$1
shift
case $check in
    tests)
        run -t 60 -n '^test result' "Test server and client" \
            cargo test --release --locked ${TARGET:+--target "$TARGET"} -p hm-protocol -p hm-server -p hm-client "$@"
        ;;
    server) run -t 20 -n '^server' "The server runs" bash .github/scripts/server.sh ;;
    import) run -t 15 -f "$broken" "Import" "$GODOT" --headless --path game --import ;;
    smoke) script smoke "Smoke test" ;;
    ui) script ui "Every window opens" ;;
    pad) script pad "Gamepad" ;;
    draw)
        mkdir -p pictures
        pictures=$PWD/pictures
        # Git Bash has its own names for drives, which Godot does not know.
        [ "$RUNNER_OS" != Windows ] || pictures=$(pwd -W)/pictures
        run -t 10 -f "$broken" -n '^render' "Draw" \
            "$GODOT" --path game --audio-driver Dummy --rendering-driver "$DRIVER" \
            --script res://tests/render.gd -- "$pictures"
        ;;
    export) run -t 20 "Export" scripts/export.sh "$PLATFORM" --no-build ;;
    exported) run -t 5 -f "$broken" -n '^exported' "The exported game starts" bash .github/scripts/exported.sh ;;
    *) echo "check.sh: there is no check '$check'" >&2; exit 2 ;;
esac
