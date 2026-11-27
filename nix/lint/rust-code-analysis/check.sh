#!/usr/bin/env bash
paths=()
for file in "$@"; do
  paths+=(--paths "$file")
done

failed=0
while IFS=$'\t' read -r location item metric value limit; do
  gum log --structured --level error -- "$metric over limit" at "$location" \
    item "$item" value "$value" limit "$limit"
  failed=1
done < <(
  rust-code-analysis-cli --metrics --output-format json "${paths[@]}" |
    jq -r --argjson limits "$(cat "$LIMITS")" -f "$PROGRAM"
)

exit "$failed"
