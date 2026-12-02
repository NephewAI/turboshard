#!/usr/bin/env bash
# Copies a member's sources and adds the action.yml its derive generates.
out=$1 source=$2 action_yml=$3

cp -r --no-preserve=mode "$source" "$out"
install -D "$action_yml" "$out/action/action.yml"
