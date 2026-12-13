#!/usr/bin/env bash
# compare.sh <job> <job>: the CONTRACT lines of two jobs of this run must match.
set -euo pipefail

log() {
  gum log --structured --level "$1" -- "$2" "${@:3}"
}

markers() {
  local name=$1 id
  local base=repos/$GITHUB_REPOSITORY/actions
  id=$(gh api --paginate \
    "$base/runs/$GITHUB_RUN_ID/attempts/$GITHUB_RUN_ATTEMPT/jobs" \
    --jq ".jobs[] | select(.name | endswith(\"$name\")) | .id")
  [[ -n $id ]] || {
    log error "no such job" job "$name"
    exit 1
  }
  # a step's line starts with CONTRACT after the timestamp; the runner's
  # echoes of scripts and inputs never do, and the logs keep colours
  gh api --allow-escape-sequences "$base/jobs/$id/logs" |
    tr -d '\r' | sed -n 's/^[^ ]* \(CONTRACT .*\)$/\1/p' | sort
}

dir=$(mktemp -d)
markers "$1" >"$dir/a"
markers "$2" >"$dir/b"
log info "markers" job "$1" lines "$(wc -l <"$dir/a")"
log info "markers" job "$2" lines "$(wc -l <"$dir/b")"

# The post steps must have run, and each leg must have reported every effect.
grep -q '^CONTRACT post.composite' "$dir/a"
grep -q '^CONTRACT post.js' "$dir/a"
for kind in dot negated glob; do
  grep -Eq "^CONTRACT hash.$kind=[0-9a-f]{64}\$" "$dir/a"
done
if ! diff -u "$dir/a" "$dir/b"; then
  log error "the legs differ" a "$1" b "$2"
  exit 1
fi
log info "the legs match"
