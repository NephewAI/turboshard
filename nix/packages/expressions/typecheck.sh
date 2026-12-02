#!/usr/bin/env bash
# Type-checks the helper against its library's types, under strict tsc.
out=$1 script=$2 config=$3 manifest=$4 modules=$5

cp "$script" expressions.ts
cp "$config" tsconfig.json
cp "$manifest" package.json
ln -s "$modules" node_modules
tsc -p .
touch "$out"
