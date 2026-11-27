#!/usr/bin/env bash
paths=()
for file in "$@"; do
  paths+=(--paths "$file")
done

metrics=$(rust-code-analysis-cli --metrics --output-format json "${paths[@]}")
report=$(jq -r --argjson limits "$(cat "$LIMITS")" -f "$PROGRAM" <<<"$metrics")

failed=0
while IFS=$'\t' read -r location item metric value limit; do
  if [[ -n $location ]]; then
    gum log --structured --level error -- "$metric over limit" at "$location" \
      item "$item" value "$value" limit "$limit"
    failed=1
  fi
done <<<"$report"

exit "$failed"
