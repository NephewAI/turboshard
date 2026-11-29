#!/usr/bin/env bash
# Lays out the expression helper beside GitHub's library, unpacked as
# node_modules/@actions/expressions.
out=$1 library=$2 script=$3

mkdir -p "$out/node_modules/@actions/expressions"
tar -xzf "$library" -C "$out/node_modules/@actions/expressions" \
  --strip-components=1
cp "$script" "$out/expressions.mjs"
