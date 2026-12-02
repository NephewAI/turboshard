#!/usr/bin/env bash
# Lays out the expression helper beside its node_modules.
out=$1 modules=$2 script=$3

mkdir -p "$out"
cp -rL "$modules" "$out/node_modules"
cp "$script" "$out/expressions.ts"
