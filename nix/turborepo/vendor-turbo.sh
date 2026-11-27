#!/usr/bin/env bash
# Makes vendor/turborepo a git checkout of a pin's tag, one commit per patch.
version=${1:-$NEWEST_PIN}
root=$(git rev-parse --show-toplevel)
target=$root/vendor/turborepo
url=${TURBOREPO_URL:-https://github.com/$TURBOREPO_GITHUB}
tag=v$version

patches=()
for patch in "$root/patches/turborepo/$version"/*.patch; do
  if [[ -e $patch ]]; then
    patches+=("$patch")
  fi
done

fail() {
  gum log --structured --level error -- "$1" path "$target"
  exit 1
}

# One patch-id per line, from patch files or commits, in order.
patch_ids() {
  while read -r source; do
    git -C "$target" patch-id --stable <"$source" | cut -d' ' -f1
  done
}

if [[ ! -d $target/.git ]]; then
  if [[ -e $target ]] && [[ -n $(ls -A "$target") ]]; then
    fail "vendor/turborepo exists but is not a git checkout; remove it"
  fi
  mkdir -p "$(dirname "$target")"
  gum log --structured --level info -- "cloning turborepo" tag "$tag"
  git -c advice.detachedHead=false clone --quiet --depth 1 --branch "$tag" \
    "$url" "$target"
fi

if ! git -C "$target" rev-parse --verify --quiet "$tag^{commit}" \
  >/dev/null; then
  git -C "$target" fetch --quiet --depth 1 origin tag "$tag"
fi
base=$(git -C "$target" rev-parse "$tag^{commit}")

if ! git -C "$target" merge-base --is-ancestor "$base" HEAD; then
  if [[ -n $(git -C "$target" status --porcelain) ]]; then
    fail "vendor/turborepo is on another version and has changes"
  fi
  git -C "$target" -c advice.detachedHead=false checkout --quiet "$base"
fi

commits=$(git -C "$target" rev-list --reverse "$base..HEAD")
if [[ -n $commits ]]; then
  # Compare patch contents, so a commit's message and date don't matter.
  applied=$(
    while read -r commit; do
      git -C "$target" show --format= "$commit" |
        git -C "$target" patch-id --stable | cut -d' ' -f1
    done <<<"$commits"
  )
  wanted=$(printf '%s\n' "${patches[@]}" | patch_ids)
  if [[ $applied != "$wanted" ]]; then
    gum log --structured --level error -- \
      "vendor/turborepo has commits other than patches/turborepo/$version" \
      keep "nix run .#export-turbo-patches -- $version saves them as patches" \
      reset "git -C vendor/turborepo reset --hard v$version, then vendor-turbo"
    exit 1
  fi
  gum log --structured --level info -- "already patched" tag "$tag" \
    patches "${#patches[@]}"
  exit 0
fi

if ((${#patches[@]} > 0)); then
  committer=(
    -c user.name=turboshard -c user.email=turboshard@localhost
    -c commit.gpgsign=false
  )
  if ! git -C "$target" "${committer[@]}" am --quiet "${patches[@]}"; then
    git -C "$target" am --abort
    fail "a patch does not apply to the tag"
  fi
fi
gum log --structured --level info -- "vendored turborepo" tag "$tag" \
  patches "${#patches[@]}"
