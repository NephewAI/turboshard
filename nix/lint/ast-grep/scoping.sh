#!/usr/bin/env bash
# Scans a fixture tree, so each rule's files and ignores decide what it flags.
out=$1 source=$2

cp -r --no-preserve=mode "$source" "$PWD/tree"
cd tree || exit
cp -r "$source/.ast-grep/rule-tests/scoping/tree/." .
rm -r .ast-grep/rule-tests

matches=$(ast-grep scan --json=stream || true)
actual=$(jq -r '[.file, .ruleId] | @tsv' <<<"$matches" | sort -u)
expected=$(sort -u "$source/.ast-grep/rule-tests/scoping/expected.tsv")

if [[ $actual != "$expected" ]]; then
  gum log --structured --level error -- \
    "rules flagged other files than expected"
  diff <(echo "$expected") <(echo "$actual") || true
  exit 1
fi
touch "$out"
