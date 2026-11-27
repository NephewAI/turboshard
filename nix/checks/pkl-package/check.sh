#!/usr/bin/env bash
# Renders each examples/*/.github/turboshard.pkl through the generated Pkl
# package, loads the result with the config parser, and compares it with the
# YAML twin.
out=$1 generate=$2 load=$3 examples=$4

work=$(mktemp -d)
export HOME=$work
"$generate" "$work/package"

failed=0
for twin in "$examples"/*/.github/turboshard.pkl; do
  name=$(basename "$(dirname "$(dirname "$twin")")")
  written=${twin%.pkl}.yml
  sed "s|^amends .*|amends \"$work/package/TurboShard.pkl\"|" "$twin" \
    >"$work/$name.pkl"
  if ! pkl eval "$work/$name.pkl" -o "$work/$name.yml"; then
    gum log --structured --level error -- "pkl rejected the twin" \
      example "$name"
    failed=1
    continue
  fi
  "$load" "$work/$name.yml" >"$work/$name.rendered.json"
  "$load" "$written" >"$work/$name.written.json"
  if ! diff "$work/$name.written.json" "$work/$name.rendered.json"; then
    gum log --structured --level error -- "the twin renders to another config" \
      example "$name"
    failed=1
  fi
done

if ! pkl project package "$work/package" --output-path "$work/dist" \
  --skip-publish-check; then
  gum log --structured --level error -- "the package doesn't build"
  failed=1
fi

if ((failed == 0)); then
  touch "$out"
fi
exit "$failed"
