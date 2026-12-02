#!/usr/bin/env bash
# Validates every example and fixture config against the generated JSON Schema.
out=$1 schema=$2 examples=$3 fixtures=$4

check-jsonschema --schemafile "$schema" \
  "$examples"/*/.github/turboshard.yml \
  "$fixtures"/*/.github/turboshard.yml
touch "$out"
