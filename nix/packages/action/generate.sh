#!/usr/bin/env bash
# Runs the config example, which writes the schema and the Pkl package.
out=$1 generate=$2

mkdir "$out"
"$generate" "$out"
