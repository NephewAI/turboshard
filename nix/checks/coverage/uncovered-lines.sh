#!/usr/bin/env bash
# Fails on any line of the crate's own files that its tests and doc tests miss.
out=$1 lcov=$2 directory=$3

# A path dependency is its own crate's gate, so only this crate's files count.
lines=$(awk -F'[:,]' -v crate="/$directory/" '
  /^SF:/ { mine = index($0, crate) > 0; file = substr($0, 4) }
  mine && /^DA:/ { print ($3 > 0 ? "covered" : "uncovered"), file ":" $2 }
' "$lcov")

if ! grep -q '^covered' <<<"$lines"; then
  gum log --structured --level error -- "no coverage data" crate "$directory"
  exit 1
fi

failed=0
while read -r state at; do
  if [[ $state == uncovered ]]; then
    gum log --structured --level error -- "line not covered" at "$at"
    failed=1
  fi
done <<<"$lines"

if ((failed == 0)); then
  cp "$lcov" "$out"
fi
exit "$failed"
