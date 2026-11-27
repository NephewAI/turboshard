#!/usr/bin/env bash
# Lays out the listed action repository: action.yml, its installer and docs,
# and the config schema and Pkl package when they are generated.
out=$1 action_yml=$2 install_sh=$3 readme=$4 generated=${5:-}

mkdir -p "$out"
cp "$action_yml" "$out/action.yml"
cp "$install_sh" "$out/install.sh"
cp "$readme" "$out/README.md"
if [[ -n $generated ]]; then
  cp "$generated/turboshard.schema.json" "$generated/TurboShard.pkl" \
    "$generated/PklProject" "$out/"
fi
