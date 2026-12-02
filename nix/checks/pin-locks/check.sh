#!/usr/bin/env bash
# Fails when a pin's Cargo.lock is out of date for its vendored turbo.
out=$1 source=$2 vendor=$3 version=$4

export CARGO_HOME=$PWD/cargo-home
cd "$source" || exit
if ! cargo metadata --format-version 1 --locked --offline \
  --config 'source.crates-io.replace-with="vendored"' \
  --config "source.vendored.directory=\"$vendor\"" >/dev/null; then
  gum log --structured --level error -- \
    "the lock does not satisfy the manifests; re-run pin-turbo" \
    pin "pins/$version/Cargo.lock"
  exit 1
fi
touch "$out"
