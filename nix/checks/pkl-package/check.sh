#!/usr/bin/env bash
# Renders each examples/*/.github/turboshard.pkl through the generated Pkl
# package, loads the result with the config parser, and compares it with the
# YAML twin. The negative cases fail where they should: cross-key mistakes in
# Pkl, exclusive keys in the loader.
out=$1 package=$2 load=$3 examples=$4 negative=$5

work=$(mktemp -d)
export HOME=$work
cp -r "$package" "$work/package"
chmod -R u+w "$work/package"

amend_package() {
  sed "s|^amends .*|amends \"$work/package/TurboShard.pkl\"|" "$1" >"$2"
}

failed=0
for twin in "$examples"/*/.github/turboshard.pkl; do
  name=$(basename "$(dirname "$(dirname "$twin")")")
  written=${twin%.pkl}.yml
  amend_package "$twin" "$work/$name.pkl"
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

for case in "$negative"/eval/*.pkl; do
  amend_package "$case" "$work/eval.pkl"
  if pkl eval "$work/eval.pkl" -o "$work/eval.yml" 2>/dev/null; then
    gum log --structured --level error -- "pkl accepted a cross-key mistake" \
      case "$(basename "$case")"
    failed=1
  fi
done

for case in "$negative"/load/*.pkl; do
  amend_package "$case" "$work/load.pkl"
  if ! pkl eval "$work/load.pkl" -o "$work/load.yml"; then
    gum log --structured --level error -- "pkl refused what the loader checks" \
      case "$(basename "$case")"
    failed=1
  elif "$load" "$work/load.yml" >/dev/null 2>&1; then
    gum log --structured --level error -- "the loader accepted exclusive keys" \
      case "$(basename "$case")"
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
