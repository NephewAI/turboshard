#!/usr/bin/env bash
# Adds pins/<version>: the tag's toolchain, hash and lock, the patches carried
# from the previous pin, and the kitchen-sink fixture moved to the new tag.
version=${1:-}
github=https://github.com/$TURBOREPO_GITHUB
raw=https://raw.githubusercontent.com/$TURBOREPO_GITHUB/v$version
root=$(git rev-parse --show-toplevel)
pin=$root/pins/$version
patches=$root/patches/turborepo
fixture=$root/tests/fixtures/kitchen-sink

fail() {
  gum log --structured --level error -- "$1"
  exit 1
}

if [[ ! $version =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
  fail "usage: nix run .#pin-turbo -- <x.y.z>"
fi
if [[ -e $pin ]]; then
  fail "pins/$version exists already"
fi
if [[ -n $(git -C "$root" status --porcelain) ]]; then
  fail "the working tree has changes; commit or stash them first"
fi

previous=$(find "$root/pins" -mindepth 1 -maxdepth 1 -type d \
  -printf '%f\n' | sort -V | tail -n 1)
if [[ -z $previous ]]; then
  fail "no earlier pin to carry the patches from"
fi

stage=$(mktemp -d)
finished=
cleanup() {
  rm -rf "${stage:?}"
  if [[ -z $finished ]]; then
    git -C "$root" checkout --quiet -- Cargo.lock tests/fixtures
    git -C "$root" clean --quiet -fd -- tests/fixtures
    rm -rf "${patches:?}/${version:?}"
    gum log --structured --level error -- \
      "pinning failed; Cargo.lock and the fixture are restored" \
      next "nix run .#vendor-turbo -- $previous resets vendor/turborepo"
  fi
}
trap cleanup EXIT

# Carry the patches first, so a patch that no longer applies fails early.
if [[ -d $patches/$previous ]]; then
  cp -r "$patches/$previous" "$patches/$version"
fi
if ! vendor-turbo "$version"; then
  gum log --structured --level error -- \
    "could not vendor v$version; if a patch fails, port it by hand" \
    port "git -C vendor/turborepo am --3way ../../patches/turborepo/$previous/*"
  gum log --structured --level error -- \
    "then run: nix run .#export-turbo-patches -- $version, and pin again"
  exit 1
fi

mkdir "$stage/pin"
curl -fsSL "$raw/rust-toolchain.toml" |
  grep -E '^(\[toolchain\]|channel|profile|components)' \
    >"$stage/pin/rust-toolchain.toml"
nix flake prefetch --json "github:$TURBOREPO_GITHUB/v$version" |
  jq -r .hash >"$stage/pin/turborepo.hash"
cp "$root/Cargo.lock" "$stage/previous.lock"

# Start from turbo's resolution, so turbo's crates keep its versions.
curl -fsSL "$raw/Cargo.lock" >"$root/Cargo.lock"
# Cargo.toml patches crates from a link that the dev shell would make.
link-patched "$PATCHED_CRATES"
cargo metadata --format-version 1 --manifest-path "$root/Cargo.toml" \
  >/dev/null
ln -s ../../Cargo.lock "$stage/pin/Cargo.lock"

# Carry the kitchen-sink fixture to the new tag: apply turbo's own changes
# between the previous pin's example and this one, then pin turbo exactly.
if [[ -d $fixture ]]; then
  tmp=$stage/fixture
  vendored=$root/vendor/turborepo
  git -C "$vendored" fetch --quiet --depth 1 origin tag "v$previous"
  mkdir -p "$tmp/a" "$tmp/b"
  git -C "$vendored" archive "v$previous" examples/kitchen-sink |
    tar -x -C "$tmp/a" --strip-components=2
  cp -a "$vendored/examples/kitchen-sink/." "$tmp/b/"
  (cd "$tmp" && diff -ruN --exclude=node_modules a b || true) |
    patch -p1 -d "$fixture" --no-backup-if-mismatch ||
    gum log --structured --level warn -- "fixture patch has rejects" \
      path "$fixture"
  grep -rlE '"(eslint-plugin-)?turbo": "' "$fixture" \
    --include=package.json --exclude-dir=node_modules |
    xargs -r sed -i -E \
      "s/(\"(eslint-plugin-)?turbo\": \")[0-9.]+\"/\1$version\"/"
  (cd "$fixture" && pnpm install --lockfile-only)
fi

# Only now touch the pins: the old newest keeps a real copy of its lock.
mv "$stage/pin" "$pin"
if [[ -L $root/pins/$previous/Cargo.lock ]]; then
  rm "$root/pins/$previous/Cargo.lock"
  cp "$stage/previous.lock" "$root/pins/$previous/Cargo.lock"
fi
finished=1
gum log --structured --level info -- "pinned turbo" version "$version" \
  source "$github"
gum log --structured --level warn -- \
  "check the carried patches, then nix flake check" version "$version"
