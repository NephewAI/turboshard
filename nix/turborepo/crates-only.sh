#!/usr/bin/env bash
# Copies what cargo and the parity tests read from a turborepo checkout.
out=$1 source=$2

mkdir -p "$out/packages/turbo-types/src/json" "$out/packages/turbo-repository" \
  "$out/turborepo-tests/integration" "$out/examples"
cp "$source/Cargo.toml" "$source/version.txt" "$out/"
cp -r "$source/crates" "$out/crates"
cp -r "$source/packages/turbo-repository/rust" \
  "$out/packages/turbo-repository/"
# turborepo-frameworks includes this file.
cp "$source/packages/turbo-types/src/json/frameworks.json" \
  "$out/packages/turbo-types/src/json/"
cp -r "$source/turborepo-tests/integration/fixtures" \
  "$out/turborepo-tests/integration/"
cp -r "$source/examples/kitchen-sink" "$out/examples/"
