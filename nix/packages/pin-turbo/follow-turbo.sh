#!/usr/bin/env bash
# Pins turbo's latest release on a pushed branch, and says in GITHUB_OUTPUT
# whether the workflow should open a pull request, an issue or nothing.
output=${GITHUB_OUTPUT:-/dev/stdout}
version=$(npm view turbo version)
root=$(git rev-parse --show-toplevel)

say() {
  printf 'action=%s\nversion=%s\n' "$1" "$version" >>"$output"
}

if [[ -z $version || -d $root/pins/$version ]]; then
  say none
  exit 0
fi

pin-turbo "$version"

# Patches are ported by hand; pin-turbo warns when they are missing.
if [[ ! -d $root/patches/turborepo/$version ]]; then
  open=$(gh issue list --label turbo-follow \
    --search "v$version in:title" --json number --jq length)
  if ((open == 0)); then
    say issue
  else
    say none
  fi
  exit 0
fi

git switch -c "turbo-$version"
find pins -mindepth 1 -maxdepth 1 -printf '%f\n' | sort -V |
  head -n -3 | xargs -r -I{} git rm -rq "pins/{}"
git add -A
git -c user.name=turboshard-bot -c user.email=bot@nephew.ai \
  commit -m "Support turbo $version"
git push origin "turbo-$version"
say pr
