#!/usr/bin/env bash
# Builds the game's native library into game/bin. Usage: scripts/build.sh [--release]
set -euo pipefail
cd "$(dirname "$0")/.."

profile=debug
args=()
for arg in "$@"; do
    case $arg in
        --release) profile=release; args+=(--release) ;;
        --debug) ;;
        *) echo "usage: scripts/build.sh [--release]" >&2; exit 2 ;;
    esac
done

cargo build -p hm-client ${args[@]+"${args[@]}"}

case $(uname -s) in
    Darwin) lib=libhm_client.dylib ;;
    MINGW* | MSYS* | CYGWIN*) lib=hm_client.dll ;;
    *) lib=libhm_client.so ;;
esac
mkdir -p game/bin
# Replace rather than overwrite: a running game still has the old file mapped.
cp "${CARGO_TARGET_DIR:-target}/$profile/$lib" "game/bin/$lib.new"
mv -f "game/bin/$lib.new" "game/bin/$lib"
echo "game/bin/$lib ($profile)"
