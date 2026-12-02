#!/usr/bin/env bash
out=$1 committed=$2 expected=$3

if ! diff -u --label committed --label current "$committed" "$expected"; then
  gum log --level error -- \
    "Cargo.nix was generated from different inputs; run regenerate-cargo-nix"
  exit 1
fi

touch "$out"
