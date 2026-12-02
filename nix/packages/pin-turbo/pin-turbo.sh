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
link=$root/.enter-the-dev-shell/turborepo-patched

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
checkout=$stage/turborepo
copied=
finished=
cleanup() {
  rm -rf "${stage:?}"
  link-patched "$PATCHED_CRATES"
  if [[ -z $finished ]]; then
    git -C "$root" checkout --quiet -- Cargo.lock Cargo.nix Cargo.nix.inputs \
      tests/fixtures
    git -C "$root" clean --quiet -fd -- tests/fixtures \
      "pins/$previous/Cargo.nix"*
    if [[ -n $copied ]]; then
      rm -rf "${patches:?}/${version:?}"
    fi
    gum log --structured --level error -- \
      "pinning failed; the lock, Cargo.nix and the fixture are restored"
  fi
}
trap cleanup EXIT

# Carry the patches first, so a patch that no longer applies fails early.
if [[ ! -d $patches/$version && -d $patches/$previous ]]; then
  cp -r "$patches/$previous" "$patches/$version"
  copied=1
fi
if ! edit-turbo "$version" "$checkout" >/dev/null; then
  gum log --structured --level error -- \
    "could not patch v$version; port the patches by hand" \
    port "edit-turbo $previous; git rebase --onto v$version v$previous"
  exit 1
fi

# The previous pin stops using the root files, so it keeps its own Cargo.nix.
regenerate-cargo-nix "$previous" "pins/$previous"

mkdir "$stage/pin"
curl -fsSL "$raw/rust-toolchain.toml" |
  grep -E '^(\[toolchain\]|channel|profile|components)' \
    >"$stage/pin/rust-toolchain.toml"
nix flake prefetch --json "github:$TURBOREPO_GITHUB/v$version" |
  jq -r .hash >"$stage/pin/turborepo.hash"
cp "$root/Cargo.lock" "$stage/previous.lock"

# Start from turbo's resolution, so turbo's crates keep its versions.
curl -fsSL "$raw/Cargo.lock" >"$root/Cargo.lock"
# Cargo.toml reads turbo from a link, which points at the new checkout here.
link-patched "$PATCHED_CRATES"
ln -sfn "$checkout" "$link"
cargo metadata --format-version 1 --manifest-path "$root/Cargo.toml" \
  >/dev/null
ln -s ../../Cargo.lock "$stage/pin/Cargo.lock"

# Carry the kitchen-sink fixture to the new tag: apply turbo's own changes
# between the previous pin's example and this one, then pin turbo exactly.
if [[ -d $fixture ]]; then
  tmp=$stage/fixture
  git -C "$checkout" fetch --quiet --depth 1 origin tag "v$previous"
  mkdir -p "$tmp/a" "$tmp/b"
  git -C "$checkout" archive "v$previous" examples/kitchen-sink |
    tar -x -C "$tmp/a" --strip-components=2
  cp -a "$checkout/examples/kitchen-sink/." "$tmp/b/"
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
regenerate-cargo-nix "$version" .
finished=1
gum log --structured --level info -- "pinned turbo" version "$version" \
  source "$github"
gum log --structured --level warn -- \
  "check the carried patches, then nix flake check" version "$version"
