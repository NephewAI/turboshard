#!/usr/bin/env bash
# Runs the rule tests, snapshots included, from a copy of the rules.
out=$1 source=$2

cd "$source" || exit
ast-grep test
touch "$out"
