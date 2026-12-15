#!/usr/bin/env bash
# Lays out the action tree that a release commits: action.yml, its launcher, the
# expression helper and its library, both binaries brotli-compressed, the docs,
# and the config schema and Pkl package when they are generated.
out=$1 action_yml=$2 launcher=$3 readme=$4 helper=$5 generated=$6
shift 6

mkdir -p "$out/bin"
cp "$action_yml" "$out/action.yml"
cp "$launcher" "$out/index.ts"
cp "$helper/expressions.ts" "$out/expressions.ts"
cp -rL "$helper/node_modules" "$out/node_modules"
cp "$readme" "$out/README.md"
if [[ -n $generated ]]; then
  cp "$generated"/* "$out/"
fi
while (($# > 0)); do
  mkdir -p "$out/bin/$1"
  brotli -q 11 -c "$2" >"$out/bin/$1/turboshard.br"
  shift 2
done
