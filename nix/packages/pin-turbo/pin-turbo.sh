#!/usr/bin/env bash
# Adds pins/<version> from turbo's tag and its own Cargo.lock resolution.
version=$1
github=https://github.com/$TURBOREPO_GITHUB
raw=https://raw.githubusercontent.com/$TURBOREPO_GITHUB/v$version
root=$(git rev-parse --show-toplevel)
pin=$root/pins/$version

mkdir -p "$pin"
curl -fsSL "$raw/rust-toolchain.toml" |
  grep -E '^(\[toolchain\]|channel|profile|components)' \
    >"$pin/rust-toolchain.toml"
nix flake prefetch --json "github:$TURBOREPO_GITHUB/v$version" |
  jq -r .hash >"$pin/turborepo.hash"

# Start from turbo's resolution, so turbo's crates keep its versions.
curl -fsSL "$raw/Cargo.lock" >"$root/Cargo.lock"
vendor-turbo "$version"
# Cargo.toml patches bolero from a link that the dev shell would make.
link-patched "$PATCHED_BOLERO"
cargo metadata --format-version 1 --manifest-path "$root/Cargo.toml" >/dev/null
cp "$root/Cargo.lock" "$pin/Cargo.lock"
gum log --structured --level info -- "pinned turbo" version "$version" \
  source "$github"
gum log --structured --level warn -- \
  "port patches/turborepo to the new tag" version "$version"
