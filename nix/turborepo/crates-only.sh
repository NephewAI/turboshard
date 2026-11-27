#!/usr/bin/env bash
# Copies what cargo reads from a turborepo checkout as path dependencies.
out=$1 source=$2

mkdir -p "$out/packages/turbo-types/src/json" "$out/packages/turbo-repository"
cp "$source/Cargo.toml" "$source/version.txt" "$out/"
cp -r "$source/crates" "$out/crates"
cp -r "$source/packages/turbo-repository/rust" \
  "$out/packages/turbo-repository/"
# turborepo-frameworks includes this file.
cp "$source/packages/turbo-types/src/json/frameworks.json" \
  "$out/packages/turbo-types/src/json/"
