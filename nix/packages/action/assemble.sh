#!/usr/bin/env bash
# Lays out the listed action repository: action.yml, its launcher and installer,
# the expression helper and its library, the docs, and the config schema and Pkl
# package when they are generated.
out=$1 action_yml=$2 launcher=$3 install_sh=$4 readme=$5 helper=$6
generated=${7:-}

mkdir -p "$out"
cp "$action_yml" "$out/action.yml"
cp "$launcher" "$out/index.js"
cp "$install_sh" "$out/install.sh"
cp "$helper/expressions.mjs" "$out/expressions.mjs"
cp -rL "$helper/node_modules" "$out/node_modules"
cp "$readme" "$out/README.md"
if [[ -n $generated ]]; then
  cp "$generated/turboshard.schema.json" "$generated/TurboShard.pkl" \
    "$generated/PklProject" "$out/"
fi
