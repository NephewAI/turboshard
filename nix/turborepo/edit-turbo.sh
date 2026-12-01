#!/usr/bin/env bash
# Prints a throwaway git checkout of a pin's tag, one commit per patch.
version=${1:-$NEWEST_PIN}
root=$(git rev-parse --show-toplevel)
dir=${2:-${TMPDIR:-/tmp}/turboshard-turborepo-$version}
url=${TURBOREPO_URL:-https://github.com/$TURBOREPO_GITHUB}
tag=v$version

fail() {
  gum log --structured --level error -- "$1" path "$dir" >&2
  exit 1
}

if [[ -e $dir ]]; then
  fail "the checkout exists; remove it or give another path"
fi
git -c advice.detachedHead=false clone --quiet --depth 1 --branch "$tag" \
  "$url" "$dir"

patches=("$root/patches/turborepo/$version"/*.patch)
if [[ -e ${patches[0]} ]]; then
  committer=(
    -c user.name=turboshard -c user.email=turboshard@localhost
    -c commit.gpgsign=false
  )
  if ! git -C "$dir" "${committer[@]}" am --quiet "${patches[@]}"; then
    git -C "$dir" am --abort
    fail "a patch does not apply; port it with git am --3way in the checkout"
  fi
fi
gum log --structured --level info -- \
  "commit edits here, then nix run .#export-turbo-patches -- <path>" \
  tag "$tag" >&2
printf '%s\n' "$dir"
