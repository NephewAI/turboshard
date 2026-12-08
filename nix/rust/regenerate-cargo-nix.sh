#!/usr/bin/env bash
# Regenerates Cargo.nix from the lock and records its inputs.
root=$(git rev-parse --show-toplevel)
cd "$root" || exit
patches=(patches/turborepo/*.patch)

gum log --level info -- "generating Cargo.nix"
crate2nix generate --output Cargo.nix

mapfile -t manifests < <(
  for manifest in crates/*/Cargo.toml tests/parity/Cargo.toml; do
    printf '%s\n' "$manifest"
  done | LC_ALL=C sort
)

{
  sha256sum Cargo.lock Cargo.toml "${manifests[@]}"
  printf '%s' "$TURBO_INPUT_LINES"
  for patch in "${patches[@]}"; do
    sha256sum "$patch"
  done
  crate2nix --version
} >Cargo.nix.inputs

gum log --structured --level info -- "recorded Cargo.nix inputs" \
  manifests "${#manifests[@]}" patches "${#patches[@]}"
