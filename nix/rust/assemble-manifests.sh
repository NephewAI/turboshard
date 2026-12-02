#!/usr/bin/env bash
# Builds a manifests-only cargo source with empty files for the entry points.
out=$1 base=$2 lock=$3 turborepo=$4 patched=$5 entry_points=$6
read -ra stubbed_files <<<"$entry_points"

cp -r --no-preserve=mode "$base" "$out"
cp --no-preserve=mode "$lock" "$out/Cargo.lock"
add-patched "$out" "$turborepo" "$patched"
for file in "${stubbed_files[@]}"; do
  mkdir -p "$out/$(dirname "$file")"
  touch "$out/$file"
done
