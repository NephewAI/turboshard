#!/usr/bin/env bash
# Fails unless the root Cargo.lock equals the newest pin's.
out=$1 root=$2 pin=$3 version=$4

if ! cmp -s "$root" "$pin"; then
  gum log --structured --level error -- \
    "Cargo.lock differs from the newest pin; copy it to the pin" \
    pin "pins/$version/Cargo.lock"
  exit 1
fi
touch "$out"
