#!/usr/bin/env bash
# Lays out the expression helper beside GitHub's library, as
# node_modules/@actions/expressions.
out=$1 library=$2 script=$3

mkdir -p "$out/node_modules/@actions"
cp -rL "$library" "$out/node_modules/@actions/expressions"
cp "$script" "$out/expressions.ts"
