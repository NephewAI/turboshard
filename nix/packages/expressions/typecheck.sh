#!/usr/bin/env bash
# Type-checks the helper and the launcher against their types, under strict tsc.
out=$1 helper=$2 launcher=$3 config=$4 manifest=$5 modules=$6

cp "$helper" expressions.ts
cp "$launcher" index.ts
cp "$config" tsconfig.json
cp "$manifest" package.json
ln -s "$modules" node_modules
tsc -p .
touch "$out"
