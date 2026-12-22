#!/usr/bin/env bash
# Builds the game's native library into game/bin. Usage: scripts/build.sh [--release] [--universal] [--bench]
# --universal is for macOS: one library for both Apple silicon and Intel, as exports need.
# --bench adds the made-up world of scripts/bench.sh. Never export that.
set -euo pipefail
cd "$(dirname "$0")/.."

profile=debug
universal=false
args=()
for arg in "$@"; do
    case $arg in
        --release) profile=release; args+=(--release) ;;
        --debug) ;;
        --universal) universal=true ;;
        --bench) args+=(--features fixture) ;;
        *) echo "usage: scripts/build.sh [--release] [--universal] [--bench]" >&2; exit 2 ;;
    esac
done

case $(uname -s) in
    Darwin) lib=libhm_client.dylib ;;
    MINGW* | MSYS* | CYGWIN*) lib=hm_client.dll ;;
    *) lib=libhm_client.so ;;
esac
target_dir=${CARGO_TARGET_DIR:-target}
mkdir -p game/bin
# Replace rather than overwrite: a running game still has the old file mapped.
if $universal; then
    halves=()
    for target in aarch64-apple-darwin x86_64-apple-darwin; do
        rustup target add "$target"
        cargo build -p hm-client ${args[@]+"${args[@]}"} --target "$target"
        halves+=("$target_dir/$target/$profile/$lib")
    done
    lipo -create -output "game/bin/$lib.new" "${halves[@]}"
else
    cargo build -p hm-client ${args[@]+"${args[@]}"}
    cp "$target_dir/$profile/$lib" "game/bin/$lib.new"
fi
if [ "$lib" = libhm_client.dylib ]; then
    # Apple silicon refuses to load unsigned code.
    codesign --force --sign - "game/bin/$lib.new"
fi
mv -f "game/bin/$lib.new" "game/bin/$lib"
echo "game/bin/$lib ($profile)"
