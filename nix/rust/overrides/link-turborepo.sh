#!/usr/bin/env bash
# Copies a member's sources and puts turbo's tree where they read it, as a
# link or, for tests that write into it, as a writable copy.
out=$1 source=$2 turborepo=$3 how=$4

cp -r --no-preserve=mode "$source" "$out"
mkdir -p "$out/.enter-the-dev-shell"
if [[ $how == copy ]]; then
  cp -r --no-preserve=mode "$turborepo" \
    "$out/.enter-the-dev-shell/turborepo-patched"
else
  ln -s "$turborepo" "$out/.enter-the-dev-shell/turborepo-patched"
fi
