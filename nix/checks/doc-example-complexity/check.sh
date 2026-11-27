#!/usr/bin/env bash
# Checks each doc example as rustdoc compiles it, with the lint's limits and
# a cap on non-blank lines, hidden lines included.
# usage: check.sh <out> <root> <member directory>
shopt -s inherit_errexit nullglob
out=$1 root=$2 member=$3

examples=$PWD/examples
doctests=$PWD/doctests.json
mkdir "$examples"
cd "$root" || exit

# rustdoc exits 1 on dependency imports, which are not built here, but its
# JSON still lists every doctest.
rustdoc -Zunstable-options --output-format=doctest --edition 2024 \
  "$member/src/lib.rs" 2>/dev/null >"$doctests" || true
jq -j -f "$EXTRACT" "$doctests" |
  while IFS= read -r -d '' name && IFS= read -r -d '' text; do
    printf '%s' "$text" >"$examples/$name"
  done

touch "$out"
# Runs in examples/ so locations read as file:line.
cd "$examples" || exit
files=(*.rs)
violations=
if ((${#files[@]} > 0)); then
  violations=$(rust-code-analysis-cli --metrics --output-format json \
    "${files[@]/#/--paths=}" | jq -f "$OWN" |
    jq -r --argjson limits "$LIMITS" -f "$PROGRAM") || exit 1
fi
over_cap=$(jq -r --argjson limit "$LINE_LIMIT" -f "$OVER_LINE_CAP" \
  "$doctests") || exit 1
violations=$(grep . <<<"$violations"$'\n'"$over_cap" || true)
[[ -z $violations ]] && exit 0
while IFS=$'\t' read -r location item metric value limit; do
  gum log --structured --level error -- "$metric over limit" \
    at "$location" item "$item" value "$value" limit "$limit"
done <<<"$violations"
exit 1
