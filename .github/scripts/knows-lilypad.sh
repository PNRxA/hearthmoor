#!/usr/bin/env bash
# Fails unless every one of these programs and libraries was built with this address of a Lilypad server. Only reads the files
# and contacts nobody. Usage: knows-lilypad.sh <host:port/key> <file>...
set -euo pipefail

address=$1
shift
# The variable of the repository may also say that releases do without.
[[ "$address" == off || "$address" =~ ^[A-Za-z0-9.-]+:[0-9]+/[a-z0-9]+$ ]] || { echo "::error::'$address' is no address of a Lilypad server"; exit 1; }
[ "$#" -gt 0 ] || { echo "::error::There is no file to look into"; exit 1; }

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
for file in "$@"; do
    [ -s "$file" ] || { echo "::error::$file is missing"; exit 1; }
    parts=("$file")
    if [ "$(uname)" = Darwin ]; then
        # A program for two kinds of Mac is two programs, and each has to know it.
        parts=()
        for arch in $(lipo -archs "$file"); do
            lipo "$file" -thin "$arch" -output "$work/$arch" 2>/dev/null || cp "$file" "$work/$arch"
            parts+=("$work/$arch")
        done
    fi
    [ "${#parts[@]}" -gt 0 ] || { echo "::error::$file is no program"; exit 1; }
    for part in "${parts[@]}"; do
        LC_ALL=C grep -aqF -- "$address" "$part" || { echo "::error::$file (${part##*/}) was built without the address of the Lilypad server"; exit 1; }
    done
    echo "$file knows the Lilypad server"
done
