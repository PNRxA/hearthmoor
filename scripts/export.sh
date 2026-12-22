#!/usr/bin/env bash
# Exports the game to dist/<platform>. Usage: scripts/export.sh [linux|windows|macos] [--no-build]
# The platform defaults to this machine's. Its library is built in release mode first; with --no-build the one in
# game/bin is used, which is how to export for another platform.
# Needs the Godot export templates. Set GODOT to use a particular Godot 4.7 binary.
set -euo pipefail
cd "$(dirname "$0")/.."

case $(uname -s) in
    Darwin) host=macos ;;
    MINGW* | MSYS* | CYGWIN*) host=windows ;;
    *) host=linux ;;
esac
platform=$host
build=true
for arg in "$@"; do
    case $arg in
        linux | windows | macos) platform=$arg ;;
        --no-build) build=false ;;
        *) echo "usage: scripts/export.sh [linux|windows|macos] [--no-build]" >&2; exit 2 ;;
    esac
done

case $platform in
    linux) preset=Linux lib=libhm_client.so out=hearthmoor.x86_64 ;;
    windows) preset=Windows lib=hm_client.dll out=hearthmoor.exe ;;
    macos) preset=macOS lib=libhm_client.dylib out=hearthmoor.zip ;;
esac

if $build; then
    if [ "$platform" != "$host" ]; then
        echo "Cannot build $lib on $host. Put one in game/bin and pass --no-build." >&2
        exit 1
    fi
    if [ "$platform" = macos ]; then
        # The preset is universal, so both halves are needed.
        targets=(aarch64-apple-darwin x86_64-apple-darwin)
        rustup target add "${targets[@]}"
        halves=()
        for target in "${targets[@]}"; do
            cargo build -p hm-client --release --target "$target"
            halves+=("${CARGO_TARGET_DIR:-target}/$target/release/$lib")
        done
        mkdir -p game/bin
        lipo -create -output "game/bin/$lib" "${halves[@]}"
    else
        scripts/build.sh --release
    fi
elif [ ! -f "game/bin/$lib" ]; then
    echo "game/bin/$lib is missing" >&2
    exit 1
fi

godot=${GODOT:-godot}
rm -rf "dist/$platform"
mkdir -p "dist/$platform"
"$godot" --headless --path game --import
log=$(mktemp)
trap 'rm -f "$log"' EXIT
"$godot" --headless --path game --export-release "$preset" "../dist/$platform/$out" >"$log" 2>&1 || true
grep -v 'savepack' "$log" || true

# Godot can report success although something was left out. Its complaint about resources at exit is harmless.
if [ ! -s "dist/$platform/$out" ] || grep -E '^(SCRIPT )?ERROR' "$log" | grep -qv 'resources still in use at exit'; then
    echo "The export failed, see above." >&2
    exit 1
fi
cp LICENSE "dist/$platform/"
# Whoever gets the game must get the notices of everything inside it too.
notices="$PWD/dist/$platform/LICENSE-THIRD-PARTY.txt"
cp tools/licences/client.txt "$notices"
"$godot" --headless --path tools/licences --script "$PWD/tools/licences/godot.gd" -- "$notices"
rule=$(printf '=%.0s' {1..80})
for font in game/assets/fonts/*-OFL.txt; do
    printf '\n\n%s\n\nFont: %s\n\n' "$rule" "$(basename "$font" -OFL.txt)" >>"$notices"
    cat "$font" >>"$notices"
done
# The studio audio is not under the MIT licence, so its own note goes along with it.
studio=game/assets/audio_studio
if [ -f "$studio/manifest.json" ]; then
    cp "$studio/LICENSE.md" "dist/$platform/LICENSE-AUDIO.md"
fi
echo "dist/$platform:"
ls -l "dist/$platform"
