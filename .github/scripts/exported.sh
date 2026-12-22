#!/usr/bin/env bash
# Starts the exported game of this platform without a window, for a moment.
set -euo pipefail

work=$(mktemp -d)
log=$work/start.log
case $PLATFORM in
    windows)
        program=dist/windows/hearthmoor.exe
        # A program with windows has no console to print to.
        log=$(cygpath -m "$log")
        ;;
    macos)
        ditto -x -k dist/macos/hearthmoor.zip "$work"
        app=$(find "$work" -maxdepth 1 -name '*.app')
        codesign --verify --deep --strict --verbose=2 "$app"
        lipo -info "$app"/Contents/MacOS/* "$app"/Contents/Frameworks/*.dylib
        plutil -p "$app/Contents/Info.plist"
        program=$(find "$app/Contents/MacOS" -type f)
        ;;
    linux) program=dist/linux/hearthmoor.x86_64 ;;
esac
status=0
"$program" --headless --log-file "$log" --quit-after 120 >"$work/out.log" 2>&1 || status=$?
echo "--- printed"
cat "$work/out.log"
echo "--- logged"
cat "$log"
# Without the library there is no `Game`, and the scripts fail loudly. This line is the direct proof, but goes only to
# the console, which a Windows program may not have.
if grep -q 'Initialize godot-rust' "$work/out.log"; then
    echo "exported: the native library was loaded"
elif [ -s "$work/out.log" ] || grep -E 'GDExtension|dynamic library' "$log"; then
    echo "error: the native library was not loaded"
    exit 1
fi
[ "$status" -eq 0 ] || { echo "error: the game ended with status $status"; exit 1; }
echo "exported: $program started and ended by itself"
