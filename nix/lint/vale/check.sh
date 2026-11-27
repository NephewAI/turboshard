#!/usr/bin/env bash
# Vale only fails on errors, and treefmt hides output from passing formatters.
status=0
alerts=$(vale --minAlertLevel=warning --output=line "$@") || status=$?

if ((status == 1)); then
  while IFS=: read -r file line column rule message; do
    gum log --structured --level error -- "$message" at "$file:$line:$column" \
      rule "$rule"
  done <<<"$alerts"
fi

exit "$status"
