#!/usr/bin/env bash
# Links the patched crates and a pin's turborepo where Cargo.toml reads them.
dir=$1 turborepo=$2 patched=$3

mkdir -p "$dir/.enter-the-dev-shell"
ln -s "$patched"/* "$dir/.enter-the-dev-shell/"
ln -sfn "$turborepo" "$dir/.enter-the-dev-shell/turborepo-patched"
