#!/usr/bin/env bash
# Finds out what a release says is new: NOTES, or docs/releases/$VERSION.md if that is empty. Puts it into the output "notes"
# and into the summary of the run.
set -euo pipefail

notes=${NOTES//$'\r'/}
# The box on GitHub has one line only.
notes=${notes//\\n/$'\n'}
file=docs/releases/${VERSION:?}.md
if [ -z "${notes//[[:space:]]/}" ]; then
	notes=
	[ ! -f "$file" ] || notes=$(cat "$file")
fi

# Nobody who writes notes can know this word, and so end them early and add an output of their own.
end=end-$(od -An -N16 -tx1 /dev/urandom | tr -d ' \n')
printf 'notes<<%s\n%s\n%s\n' "$end" "$notes" "$end" >> "$GITHUB_OUTPUT"
if [ -n "$notes" ]; then
	printf '# Hearthmoor %s\n\n%s\n' "$VERSION" "$notes" >> "$GITHUB_STEP_SUMMARY"
else
	echo "No notes for $VERSION, so the release only gets GitHub's link to all changes." | tee -a "$GITHUB_STEP_SUMMARY"
fi
