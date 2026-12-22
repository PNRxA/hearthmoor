#!/usr/bin/env bash
# Builds and starts the game. Usage: scripts/run.sh [--release] [-- arguments for Godot]
# Set GODOT to use a particular Godot 4.7 binary.
set -euo pipefail
cd "$(dirname "$0")/.."

build=()
while [ $# -gt 0 ]; do
    case $1 in
        --) shift; break ;;
        *) build+=("$1"); shift ;;
    esac
done
scripts/build.sh ${build[@]+"${build[@]}"}

godot=${GODOT:-godot}
# Registers the extension and imports new art and sound. The first run after a fresh clone needs it.
"$godot" --headless --path game --import
exec "$godot" --path game "$@"
