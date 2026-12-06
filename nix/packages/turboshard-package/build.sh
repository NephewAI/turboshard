#!/usr/bin/env bash
# Builds the Pkl package: the schema, the PklProject, the module Pantry writes
# from the schema and the module that renders it as YAML.
out=$1 generate=$2 cache=$3 overlay=$4 pantry=$5

work=$(mktemp -d)
export HOME=$work
mkdir "$out"
"$generate" "$out"

cp "$out/turboshard.schema.json" "$work/TurboShardSchema.json"
cp -r "$cache" "$work/cache"
chmod -R u+w "$work/cache"
(cd "$work" && pkl eval "$pantry#/generate.pkl" --cache-dir "$work/cache" \
  -m "$work/pantry" -p source=TurboShardSchema.json)

# Drops the "generated from <file:...>" doc lines of TurboShardSchema.pkl.
perl -0pe 's|\n///\n/// This module was generated.*?\n/// <file:[^\n]*\n|\n|s' \
  "$work/pantry/TurboShardSchema.pkl" >"$out/TurboShardSchema.pkl"
cp "$overlay" "$out/TurboShard.pkl"
