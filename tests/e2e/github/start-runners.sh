#!/usr/bin/env bash
# start-runners.sh <label> <count> [<label> <count>]...
# Registers self-hosted runners for the sandbox repository, all on this job's
# VM, so they share its remote-cache mock and go away with it.
set -euo pipefail

: "${SANDBOX:?}" "${RUNNER_VERSION:?}" "${RUNNER_TEMP:?}" "${GITHUB_RUN_ID:?}"
: "${TURBOSHARD_BIN:?}"
export RUNNER_ALLOW_RUNASROOT=1

tarball=$RUNNER_TEMP/runner.tgz
base=https://github.com/actions/runner/releases/download
file=actions-runner-linux-x64-$RUNNER_VERSION.tar.gz
curl -fsSL -o "$tarball" "$base/v$RUNNER_VERSION/$file"

start_one() {
  local label=$1 i=$2 dir token
  dir=$RUNNER_TEMP/runners/$label-$i
  mkdir -p "$dir"
  tar -xzf "$tarball" -C "$dir"
  token=$(gh api -X POST \
    "repos/$SANDBOX/actions/runners/registration-token" --jq .token)
  (cd "$dir" && ./config.sh --unattended --url "https://github.com/$SANDBOX" \
    --token "$token" --name "e2e-$GITHUB_RUN_ID-$label-$i" \
    --labels "$label" --no-default-labels --work _work >config.log)
  {
    echo "TURBOSHARD_BIN=$TURBOSHARD_BIN"
    echo "TURBO_API=http://localhost:8000"
    echo "TURBO_TOKEN=e2e"
    echo "TURBO_TEAMID=team_e2e"
  } >>"$dir/.env"
  (cd "$dir" && setsid nohup ./run.sh >run.log 2>&1 &)
  gum log --structured --level info -- "runner started" name "$label-$i"
}

while (($# > 0)); do
  label=$1 count=$2
  shift 2
  for i in $(seq 1 "$count"); do
    start_one "$label" "$i"
  done
done
