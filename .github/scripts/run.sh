#!/usr/bin/env bash
# Runs one step of a workflow and explains a failure in annotations, which can be read without access to the logs.
# Usage: run.sh [-t minutes] [-f regex] [-n regex] <title> <command> [arguments]
#   -t  stop the command after this long (default 30)
#   -f  also fail if a line of the output matches
#   -n  show the lines that match in a notice after success
# Works with the bash 3.2 of macOS and with Git Bash.
set -uo pipefail

minutes=30 forbidden='' notable=''
while getopts t:f:n: opt; do
    case $opt in
        t) minutes=$OPTARG ;;
        f) forbidden=$OPTARG ;;
        n) notable=$OPTARG ;;
        *) exit 2 ;;
    esac
done
shift $((OPTIND - 1))
title=$1
shift

dir=$(mktemp -d)
log=$dir/log
plain=$dir/plain
touch "$log"

# GitHub cuts a message off after 4096 characters and shows ten per step, so long text becomes several.
annotate() { # kind, title, most messages
    awk -v kind="$1" -v title="$2" -v most="$3" '
        function escape(s) { gsub(/%/, "%25", s); gsub(/\r/, "", s); return s }
        function flush() {
            if (text == "" || sent >= most) return
            sent++
            printf "::%s title=%s::%s\n", kind, heading, text
            text = ""; size = 0
        }
        BEGIN { heading = escape(title); gsub(/:/, "%3A", heading); gsub(/,/, "%2C", heading) }
        {
            line = substr($0, 1, 600)
            if (size + length(line) > 3600) flush()
            text = text (text == "" ? "" : "%0A") escape(line)
            size += length(line) + 1
        }
        END { flush() }'
}

# Into a file and not a pipe: a process left behind would keep a pipe open and this step running.
"$@" >"$log" 2>&1 </dev/null &
pid=$!
tail -n +1 -f "$log" &
tailer=$!

late=false
deadline=$((SECONDS + minutes * 60))
while kill -0 "$pid" 2>/dev/null; do
    if [ "$SECONDS" -ge "$deadline" ]; then
        late=true
        if [ -r "/proc/$pid/winpid" ]; then
            MSYS_NO_PATHCONV=1 taskkill /F /T /PID "$(cat "/proc/$pid/winpid")" >/dev/null 2>&1
        else
            pkill -9 -P "$pid" 2>/dev/null
        fi
        kill -9 "$pid" 2>/dev/null
        break
    fi
    sleep 1
done
wait "$pid" 2>/dev/null
status=$?
sleep 1
kill "$tailer" 2>/dev/null
wait "$tailer" 2>/dev/null

sed $'s/\x1b\\[[0-9;]*[A-Za-z]//g; s/\r$//' "$log" >"$plain"

reason=''
if $late; then
    reason="did not finish within $minutes minutes"
elif [ "$status" -ne 0 ]; then
    reason="exit code $status"
elif [ -n "$forbidden" ] && grep -qE "$forbidden" "$plain"; then
    reason="errors in the output"
fi

if [ -n "$reason" ]; then
    pattern='^error|^ *(SCRIPT |SHADER |USER )?ERROR|panicked|FAILED|Parse Error|[Ff]ailed to|[Cc]annot|fatal|not found|No such file|denied|[Cc]rash'
    [ -z "$forbidden" ] || pattern="$pattern|$forbidden"
    # Tests that passed are of no interest now.
    passed='^test .* \.\.\. (ok|ignored)|^test result: ok|^running [0-9]+ test|^ *(Compiling|Downloaded|Downloading) |^ *$'
    grep -vE "$passed" "$plain" >"$dir/rest"
    grep -E -A 10 "$pattern" "$dir/rest" | head -n 200 | annotate error "$title: $reason" 6
    tail -n 60 "$dir/rest" | annotate error "$title: last lines" 3
    [ -s "$plain" ] || echo "no output" | annotate error "$title: $reason" 1
    exit 1
fi
if [ -n "$notable" ]; then
    grep -E "$notable" "$plain" | head -n 40 | annotate notice "$title" 2
fi
rm -rf "$dir"
