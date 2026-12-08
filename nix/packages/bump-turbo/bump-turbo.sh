#!/usr/bin/env bash
# Follows the turborepo flake input to its tag: starts Cargo.lock from turbo's
# own, moves the kitchen-sink fixture to the tag and regenerates Cargo.nix.
root=$(git rev-parse --show-toplevel)
fixture=$root/tests/fixtures/kitchen-sink

stage=$(mktemp -d)
finished=
cleanup() {
  rm -rf "${stage:?}"
  link-patched "$PATCHED_CRATES"
  if [[ -z $finished ]]; then
    git -C "$root" checkout --quiet -- Cargo.lock Cargo.nix Cargo.nix.inputs \
      tests/fixtures
    git -C "$root" clean --quiet -fd -- tests/fixtures
    gum log --structured --level error -- \
      "bumping failed; the lock, Cargo.nix and the fixture are restored"
  fi
}
trap cleanup EXIT

# Start from turbo's resolution, so turbo's crates keep its versions.
cp --no-preserve=mode "$TURBOREPO_SRC/Cargo.lock" "$root/Cargo.lock"
link-patched "$PATCHED_CRATES"
cargo metadata --format-version 1 --manifest-path "$root/Cargo.toml" \
  >/dev/null

# Carry the kitchen-sink fixture to the new tag: apply turbo's own changes
# between the previous tag's example and this one, then pin turbo exactly.
if [[ -d $fixture ]]; then
  previous=$(jq -r '.devDependencies.turbo' "$fixture/package.json")
  old=$(nix flake prefetch --json "github:$TURBOREPO_GITHUB/v$previous" |
    jq -r .storePath)
  mkdir -p "$stage/a" "$stage/b"
  cp -r --no-preserve=mode "$old/examples/kitchen-sink/." "$stage/a/"
  cp -r --no-preserve=mode "$TURBOREPO_SRC/examples/kitchen-sink/." "$stage/b/"
  (cd "$stage" && diff -ruN --exclude=node_modules a b || true) |
    patch -p1 -d "$fixture" --no-backup-if-mismatch ||
    gum log --structured --level warn -- "fixture patch has rejects" \
      path "$fixture"
  grep -rlE '"(eslint-plugin-)?turbo": "' "$fixture" \
    --include=package.json --exclude-dir=node_modules |
    xargs -r sed -i -E \
      "s/(\"(eslint-plugin-)?turbo\": \")[0-9.]+\"/\1$TURBO_VERSION\"/"
  (cd "$fixture" && pnpm install --lockfile-only)
fi

regenerate-cargo-nix
finished=1
gum log --structured --level info -- "bumped turbo" version "$TURBO_VERSION"
gum log --structured --level warn -- \
  "check the Cargo.lock diff and the fixture, then nix flake check"
