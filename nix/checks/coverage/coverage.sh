#!/usr/bin/env bash
# Fails on any line of the member's own files that its tests and doc tests miss.
out=$1 metadata=$2 tests=$3 doctests=$4 config=$5

touch Cargo.toml
mkdir -p target "$PROFILE_DIR" objects/doc
SOURCES=$PWD
export SOURCES
nextest-binaries "$metadata" "$tests" "$PWD/target" >binaries.json

# grcov finds objects in one tree and skips symlinks, as linked copies are.
cp -r "$tests/tests" objects/
if [[ -d $tests/bin ]]; then
  cp -r "$tests/bin" objects/
fi
cp -r "$doctests/." objects/doc/

export LLVM_PROFILE_FILE=$PROFILE_DIR/%p-%m.profraw
gum log --structured --level info -- "running tests with coverage" \
  member "$MEMBER"
cargo-nextest nextest run \
  --binaries-metadata binaries.json \
  --cargo-metadata "$metadata" \
  --workspace-remap "$PWD" \
  --config-file "$config" \
  --profile ci \
  --no-tests pass \
  --color never \
  --hide-progress-bar
shopt -s nullglob
doctest_profiles=("$doctests"/doctests/*/*.profraw)
if ((${#doctest_profiles[@]} > 0)); then
  cp "${doctest_profiles[@]}" "$PROFILE_DIR"/
fi
coverage-export "$PROFILE_DIR" objects >lcov.info

# A path dependency is its own crate's gate, so only this crate's files count.
lines=$(awk -F'[:,]' -v crate="$DIRECTORY/" '
  /^SF:/ { mine = index($0, crate) > 0; file = substr($0, 4) }
  mine && /^DA:/ { print ($3 > 0 ? "covered" : "uncovered"), file ":" $2 }
' lcov.info)

if ! grep -q '^covered' <<<"$lines"; then
  gum log --structured --level error -- "no coverage data" \
    member "$MEMBER" directory "$DIRECTORY"
  exit 1
fi

failed=0
while read -r state at; do
  if [[ $state == uncovered ]]; then
    gum log --structured --level error -- "line not covered" at "$at"
    failed=1
  fi
done <<<"$lines"

mkdir -p "$out"
cp lcov.info "$out/"
exit "$failed"
