#!/usr/bin/env bash
# Writes an edit-turbo checkout's commits above its tag to patches/turborepo.
source=${1:-}
root=$(git rev-parse --show-toplevel)

fail() {
  gum log --structured --level error -- "$1" path "$source" >&2
  exit 1
}

if [[ ! -d $source/.git ]]; then
  fail "usage: nix run .#export-turbo-patches -- <edit-turbo checkout>"
fi
if [[ -n $(git -C "$source" status --porcelain) ]]; then
  fail "the checkout has uncommitted changes; commit them first"
fi
version=$(head -n 1 "$source/version.txt")
tag=v$version
target=$root/patches/turborepo/$version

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
