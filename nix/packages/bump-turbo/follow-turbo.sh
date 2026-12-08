#!/usr/bin/env bash
# Moves the turborepo input to turbo's latest release on a branch, and says in
# GITHUB_OUTPUT whether the workflow should open a pull request, an issue or
# nothing.
output=${GITHUB_OUTPUT:-/dev/stdout}
version=$(npm view turbo version)

say() {
  printf 'action=%s\nversion=%s\n' "$1" "$version" >>"$output"
}

if [[ -z $version || $version == "$CURRENT_VERSION" ]]; then
  say none
  exit 0
fi

sed -i -E "s|(turborepo/v)[0-9.]+|\1$version|" flake.nix
nix flake update turborepo

# The patches are ported by hand when they no longer apply.
if ! nix run .#bump-turbo; then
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
git add -A
git -c user.name=turboshard-bot -c user.email=bot@nephew.ai \
  commit -m "Support turbo $version"
git push origin "turbo-$version"
say pr
