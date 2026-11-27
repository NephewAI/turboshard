#!/usr/bin/env bash
# stop-runners.sh
# Stops this run's runners and removes them, with any offline e2e- runner that
# a crashed job left behind.
set -euo pipefail

: "${SANDBOX:?}" "${RUNNER_TEMP:?}" "${GITHUB_RUN_ID:?}"

pkill -f "$RUNNER_TEMP/runners/" || true

mine="e2e-$GITHUB_RUN_ID-"
gh api --paginate "repos/$SANDBOX/actions/runners" \
  --jq '.runners[] | select(.name | startswith("e2e-"))
    | [.id, .name, .status] | @tsv' |
  while IFS=$'\t' read -r id name status; do
    if [[ $name == "$mine"* || $status == offline ]]; then
      gh api -X DELETE "repos/$SANDBOX/actions/runners/$id" || true
      gum log --structured --level info -- "runner removed" name "$name" \
        status "$status"
    fi
  done
