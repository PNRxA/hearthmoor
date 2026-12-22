#!/usr/bin/env bash
# Downloads the Godot editor or its export templates for .github/actions/setup-godot, which sets the variables.
set -euo pipefail

work=$(mktemp -d)
zip=$work/download.zip

fetch() { # file name
    curl -fsSL --retry 3 --retry-all-errors -o "$zip" \
        "https://github.com/godotengine/godot/releases/download/$VERSION-stable/$1"
    local sum
    # The first is missing on some Macs, the second on Windows.
    if command -v sha512sum >/dev/null; then sum=$(sha512sum <"$zip"); else sum=$(shasum -a 512 <"$zip"); fi
    if [ "${sum%% *}" != "$SHA" ]; then
        echo "error: $1 has the wrong checksum: ${sum%% *}" >&2
        exit 1
    fi
}

case $1 in
    editor)
        fetch "Godot_v$VERSION-stable_$EDITOR_NAME.zip"
        mkdir -p ~/godot
        unzip -q -o "$zip" -d ~/godot
        if [ "$RUNNER_OS" = Linux ]; then
            mv ~/godot/"Godot_v$VERSION-stable_linux.x86_64" ~/godot/godot
        fi
        ls -l ~/godot
        ;;
    templates)
        fetch "Godot_v$VERSION-stable_export_templates.tpz"
        dir=$HOME/${TEMPLATES#"~/"}/$VERSION.stable
        mkdir -p "$dir"
        names=(templates/version.txt)
        for file in $FILES; do names+=("templates/$file"); done
        unzip -q -o -j "$zip" "${names[@]}" -d "$dir"
        ls -l "$dir"
        ;;
esac
rm -rf "$work"
