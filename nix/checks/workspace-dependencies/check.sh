#!/usr/bin/env bash
# Checks the manifests' dependencies against nix/project.nix's lists.
out=$1 source=$2

export CARGO_HOME=$PWD/cargo-home
cd "$source" || exit
metadata=$(cargo metadata --format-version 1 --no-deps --offline --locked)
report=$(jq -r --argjson banned "$BANNED" --argjson allowed "$ALLOWED" \
  -f "$PROGRAM" <<<"$metadata")

failed=0
while IFS=$'\t' read -r crate dependency reason; do
  if [[ -n $crate ]]; then
    gum log --structured --level error -- "dependency not allowed" \
      crate "$crate" dependency "$dependency" reason "$reason"
    failed=1
  fi
done <<<"$report"

if ((failed == 0)); then
  touch "$out"
fi
exit "$failed"
