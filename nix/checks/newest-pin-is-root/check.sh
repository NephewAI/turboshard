#!/usr/bin/env bash
# Fails unless the newest pin's Cargo.lock is a link to the root one.
out=$1 pins=$2 version=$3

target=$(readlink "$pins/$version/Cargo.lock" || true)
if [[ $target != ../../Cargo.lock ]]; then
  gum log --structured --level error -- \
    "the newest pin's lock must be a symlink to ../../Cargo.lock" \
    pin "pins/$version/Cargo.lock" target "$target"
  exit 1
fi
touch "$out"
