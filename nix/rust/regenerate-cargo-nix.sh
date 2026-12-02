#!/usr/bin/env bash
# Regenerates a pin's Cargo.nix (in dir, by default the newest pin's root one)
# from the root lock and records its inputs.
version=${1:-$NEWEST_PIN}
dir=${2:-}
root=$(git rev-parse --show-toplevel)
cd "$root" || exit

if [[ -z $dir ]]; then
  dir=pins/$version
  if [[ $version == "$NEWEST_PIN" ]]; then
    dir=.
  fi
fi
patches=(patches/turborepo/"$version"/*.patch)

gum log --level info -- "generating $dir/Cargo.nix"
crate2nix generate --output "$dir/Cargo.nix"

mapfile -t manifests < <(
  for manifest in crates/*/Cargo.toml tests/parity/Cargo.toml; do
    printf '%s\n' "$manifest"
  done | LC_ALL=C sort
)

{
  sha256sum Cargo.lock Cargo.toml "${manifests[@]}"
  (cd "pins/$version" && sha256sum rust-toolchain.toml turborepo.hash)
  for patch in "${patches[@]}"; do
    sha256sum "$patch"
  done
  crate2nix --version
} >"$dir/Cargo.nix.inputs"

gum log --structured --level info -- "recorded Cargo.nix inputs" \
  manifests "${#manifests[@]}" patches "${#patches[@]}"
