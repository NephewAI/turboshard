#!/usr/bin/env bash
# Type-checks the action's TypeScript and the contract actions' under strict tsc.
out=$1 config=$2 manifest=$3 modules=$4
shift 4

cp "$config" tsconfig.json
cp "$manifest" package.json
ln -s "$modules" node_modules
while (($# > 0)); do
  cp "$2" "$1"
  shift 2
done
tsc -p .
touch "$out"
