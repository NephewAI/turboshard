#!/usr/bin/env bash
# Links the patched crates that Cargo.toml's [patch.crates-io] names.
root=$(git rev-parse --show-toplevel)
mkdir -p "$root/.enter-the-dev-shell"
for patched in "$@"; do
  store_name=$(basename "$patched")
  ln -sfn "$patched" "$root/.enter-the-dev-shell/${store_name#*-}"
done
