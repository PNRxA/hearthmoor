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
annotate() { # kind, title, most messages, longest line
    awk -v kind="$1" -v title="$2" -v most="$3" -v longest="${4:-600}" '
        function escape(s) { gsub(/%/, "%25", s); gsub(/\r/, "", s); return s }
        function flush() {
            if (text == "" || sent >= most) return
            sent++
            printf "::%s title=%s::%s\n", kind, heading, text
            text = ""; size = 0
        }
        BEGIN { heading = escape(title); gsub(/:/, "%3A", heading); gsub(/,/, "%2C", heading) }
        {
            line = substr($0, 1, longest)
            if (size + length(line) > 3600) flush()
            text = text (text == "" ? "" : "%0A") escape(line)
            size += length(line) + 1
        }
        END { flush() }'
}

# Says a line only once, where it first stood, and how often it came. Short ones are left alone: they draw the frames of compiler errors.
fold_lines() {
    awk '
        { line[NR] = $0; bare = $0; gsub(/[ \t]/, "", bare); short[NR] = length(bare) < 12; count[$0]++ }
        END {
            for (i = 1; i <= NR; i++) {
                l = line[i]
                if (short[i]) print l
                else if (count[l] > 1) { print l " (" count[l] " times)"; count[l] = 0 }
                else if (count[l] == 1) print l
            }
        }'
}

# What Godot had not cleaned up when it ended, with the line after each that says where. `leaks 1` shows it, `leaks 0` all the rest.
leaks() {
    awk -v wanted="$1" '
        /(were|was) leaked|leaked at exit|resources still in use at exit/ { if (wanted) print; after = 1; next }
        after && /^[^:]*: *at: |^ *at: / { if (wanted) print; after = 0; next }
        { after = 0; if (!wanted) print }'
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
    grep -vE "$passed" "$plain" >"$dir/all"
    leaks 0 <"$dir/all" | fold_lines >"$dir/rest"
    # First what says which check failed, then everything that looks like an error, and what is always there at the end last.
    worst='panicked at'
    [ -z "$forbidden" ] || worst="$worst|$forbidden"
    grep -v FAILED "$dir/rest" >"$dir/others"
    {
        grep FAILED "$dir/rest"
        grep -E -A 4 "$worst" "$dir/others" | grep -v '^--$'
    } | head -n 60 | annotate error "$title: $reason" 3 3000
    grep -E -A 10 "$pattern" "$dir/others" | grep -v '^--$' | head -n 200 | annotate error "$title: $reason, errors" 4
    tail -n 60 "$dir/rest" | annotate error "$title: last lines" 2
    leaks 1 <"$dir/all" | fold_lines | annotate error "$title: left behind at the end" 1
    [ -s "$plain" ] || echo "no output" | annotate error "$title: $reason" 1
    exit 1
fi
if [ -n "$notable" ]; then
    grep -E "$notable" "$plain" | head -n 40 | annotate notice "$title" 2
fi
rm -rf "$dir"
