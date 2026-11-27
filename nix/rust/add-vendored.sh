#!/usr/bin/env bash
# Adds the paths Cargo.toml reads outside the repository's own files.
dir=$1 turborepo=$2 patched=$3

mkdir -p "$dir/vendor" "$dir/.enter-the-dev-shell"
cp -r --no-preserve=mode "$turborepo" "$dir/vendor/turborepo"
ln -s "$patched"/* "$dir/.enter-the-dev-shell/"
