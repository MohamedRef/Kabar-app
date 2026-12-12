#!/usr/bin/env bash
# Runs an advisory check on CI: its warnings go in the job summary under a
# heading instead of yellow annotations on every run (dozens of them hid the
# ones that need action). Errors still show as annotations, and the step
# ends with the command's own exit status.
#   scripts/ci-advisory.sh "Heading" cargo run -q -p kabar-tools -- lint --warn
set -uo pipefail
title="$1"
shift
out="$(mktemp)"
token="advisory-$RANDOM$RANDOM"
echo "::stop-commands::$token"
"$@" >"$out" 2>&1
status=$?
cat "$out"
echo "::$token::"
grep '^::error' "$out" || true
if [ -n "${GITHUB_STEP_SUMMARY:-}" ]; then
  {
    echo "### $title"
    echo
    echo '```'
    sed -E 's/^::(warning|notice|error)[^:]*:://' "$out"
    echo '```'
  } >>"$GITHUB_STEP_SUMMARY"
fi
rm -f "$out"
exit "$status"
