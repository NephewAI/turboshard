#!/usr/bin/env bash
# Copies the turborepo files that the parity tests read besides its crates.
out=$1 source=$2

mkdir -p "$out/turborepo-tests/integration" "$out/examples"
cp -r --no-preserve=mode "$source/turborepo-tests/integration/fixtures" \
  "$out/turborepo-tests/integration/"
cp -r --no-preserve=mode "$source/examples/kitchen-sink" "$out/examples/"
