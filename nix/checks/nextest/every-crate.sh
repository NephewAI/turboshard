#!/usr/bin/env bash
# Fails when a workspace crate has no test in the nextest list.
members=$(cargo metadata --format-version 1 --no-deps |
  jq -r '.packages[].name')
listing=$(cargo nextest list --workspace --message-format json)
tested=$(jq -r '.["rust-suites"][] | select(.testcases | length > 0)
  | .["package-name"]' <<<"$listing" | sort -u)

failed=0
while read -r crate; do
  if ! grep -qx "$crate" <<<"$tested"; then
    gum log --structured --level error -- "crate has no tests" crate "$crate"
    failed=1
  fi
done <<<"$members"

exit "$failed"
