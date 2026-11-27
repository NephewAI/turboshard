#!/usr/bin/env bash
# Writes vendor/turborepo's commits above the pin's tag to patches/turborepo.
version=${1:-$NEWEST_PIN}
root=$(git rev-parse --show-toplevel)
source=$root/vendor/turborepo
target=$root/patches/turborepo/$version
tag=v$version

fail() {
  gum log --structured --level error -- "$1" path "$source"
  exit 1
}

if [[ ! -d $source/.git ]]; then
  fail "vendor/turborepo is not a checkout; run nix run .#vendor-turbo first"
fi
if [[ -n $(git -C "$source" status --porcelain) ]]; then
  fail "vendor/turborepo has uncommitted changes; commit them first"
fi
if ! git -C "$source" rev-parse --verify --quiet "$tag^{commit}" \
  >/dev/null; then
  fail "vendor/turborepo has no $tag; run nix run .#vendor-turbo -- $version"
fi

# Stable files: no numbering, hashes or git version, so diffs show real change.
stage=$(mktemp -d)
trap 'rm -rf "${stage:?}"' EXIT
git -C "$source" format-patch --quiet --no-numbered --zero-commit \
  --no-signature -o "$stage" "$tag..HEAD"

mkdir -p "$target"
find "$target" -maxdepth 1 -name '*.patch' -delete
count=0
for patch in "$stage"/*.patch; do
  if [[ -e $patch ]]; then
    cp "$patch" "$target/"
    count=$((count + 1))
  fi
done
gum log --structured --level info -- "exported patches" tag "$tag" \
  count "$count" dir "patches/turborepo/$version"
