#!/usr/bin/env bash
# Links the patched crates that Cargo.toml's [patch.crates-io] names, as GC
# roots so a garbage collection cannot leave the links dangling.
root=$(git rev-parse --show-toplevel)
dir=$root/.enter-the-dev-shell
mkdir -p "$dir"
for patched in "$@"; do
  for entry in "$patched"/*; do
    rm -f "${dir:?}/$(basename "$entry")"
    nix-store --add-root "$dir/$(basename "$entry")" --indirect \
      --realise "$(readlink -f "$entry")" >/dev/null
  done
done
