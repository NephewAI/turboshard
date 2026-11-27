#!/usr/bin/env bash
# Builds the crane source: the repository, a pin's lock and vendored paths.
out=$1 base=$2 lock=$3 turborepo=$4 bolero=$5

cp -r --no-preserve=mode "$base" "$out"
cp --no-preserve=mode "$lock" "$out/Cargo.lock"
add-vendored "$out" "$turborepo" "$bolero"
