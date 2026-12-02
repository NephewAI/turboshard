#!/usr/bin/env bash
out=$1 metadata=$2 config=$3 tests=$4

# nextest wants the root manifest to exist, and reads the metadata instead.
touch Cargo.toml
mkdir -p target
nextest-binaries "$metadata" "$tests" "$PWD/target" >binaries.json

# Every crate needs a test, so a run that finds none fails.
cargo-nextest nextest run \
  --binaries-metadata binaries.json \
  --cargo-metadata "$metadata" \
  --workspace-remap "$PWD" \
  --config-file "$config" \
  --profile ci \
  --no-tests fail \
  --color never \
  --hide-progress-bar

mkdir -p "$out"
cp target/nextest/ci/junit.xml "$out"/
