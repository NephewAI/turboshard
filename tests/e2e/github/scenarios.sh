#!/usr/bin/env bash
# scenarios.sh
# Pushes one commit per scenario to the sandbox, with this build's action under
# .github/actions/turboshard, waits for its run and checks what happened.
set -euo pipefail

: "${SANDBOX:?}" "${GH_TOKEN:?}" "${ACTION_DIR:?}" "${RUNNER_TEMP:?}"
here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
fixture=$here/../../fixtures/kitchen-sink
work=$RUNNER_TEMP/sandbox
timeout_seconds=900

log() {
  gum log --structured --level "$1" -- "$2" "${@:3}"
}

fail() {
  log error "$@"
  exit 1
}

expect() {
  local what=$1
  shift
  if "$@"; then
    log info "ok" expectation "$what"
  else
    fail "expectation failed" expectation "$what"
  fi
}

git_sandbox() {
  git -C "$work" -c user.name=e2e -c user.email=e2e@localhost "$@"
}

# The fixture, the sandbox's own workflow and config, and this build's action.
assemble() {
  rm -rf "$work"
  mkdir -p "$work"
  cp -a "$fixture/." "$work/"
  cp -a "$here/sandbox/." "$work/"
  mkdir -p "$work/.github/actions"
  cp -rL --no-preserve=mode "$ACTION_DIR" "$work/.github/actions/turboshard"
  git -C "$work" init --quiet --initial-branch main
  git_sandbox remote add origin \
    "https://x-access-token:$GH_TOKEN@github.com/$SANDBOX.git"
}

# Commits what changed and pushes it; prints the commit.
push() {
  local message=$1 flag=${2:-}
  git_sandbox add --all
  git_sandbox commit --quiet --allow-empty --message "$message"
  git_sandbox push --quiet ${flag:+"$flag"} origin main
  git_sandbox rev-parse HEAD
}

# Appends a line to a source file, so the tasks that read it miss.
touch_source() {
  printf '// %s\n' "$1" >>"$work/$2"
}

api() {
  gh api "repos/$SANDBOX/$1"
}

run_of() {
  local sha=$1 deadline=$((SECONDS + 120)) id
  while ((SECONDS < deadline)); do
    id=$(api "actions/runs?head_sha=$sha&event=push" \
      --jq '.workflow_runs[0].id // empty')
    if [[ -n $id ]]; then
      echo "$id"
      return
    fi
    sleep 3
  done
  fail "no run appeared" sha "$sha"
}

wait_for() {
  local id=$1 deadline=$((SECONDS + timeout_seconds)) status
  while ((SECONDS < deadline)); do
    status=$(api "actions/runs/$id" --jq .status)
    [[ $status == completed ]] && return
    sleep 10
  done
  fail "run did not finish" run "$id"
}

conclusion() {
  api "actions/runs/$1" --jq .conclusion
}

jobs_of() {
  api "actions/runs/$1/jobs?per_page=100" --jq .jobs
}

# Shard jobs: everything but the plan and the gate.
SHARD='select(.name != "plan" and .name != "Check")'

shard_count() {
  jq "[.[] | $SHARD] | length" <<<"$1"
}

shards_on() {
  jq --arg fleet "$2" "[.[] | $SHARD
    | select((.runner_name // \"\") | contains(\"-\" + \$fleet + \"-\"))]
    | length" <<<"$1"
}

job_field() {
  jq -r --arg name "$2" --arg field "$3" '[.[] | select(.name == $name)][0]
    | .[$field] // "absent"' <<<"$1"
}

left_count() {
  jq '[.[] | select(.name | startswith("left "))] | length' <<<"$1"
}

job_conclusion() {
  job_field "$1" "$2" conclusion
}

# The plan.json the plan job uploaded, or nothing.
plan_json() {
  local id=$1 dir
  dir=$(mktemp -d)
  gh run download "$id" --repo "$SANDBOX" --name plan --dir "$dir" || true
  cat "$dir/plan.json" 2>/dev/null || echo '{}'
}

box_runners() {
  find "$RUNNER_TEMP/runners" -maxdepth 1 -name 'box-*'
}

box_count() {
  api "actions/runners" --jq '[.runners[]
    | select((.name | contains("-box-")) and .status == "online")]
    | length'
}

box_offline() {
  local dir
  while read -r dir; do
    pkill -f "$dir/" || true
  done < <(box_runners)
  local deadline=$((SECONDS + 120))
  while ((SECONDS < deadline)); do
    (($(box_count) == 0)) && return
    sleep 3
  done
  fail "the box runners did not go offline"
}

box_online() {
  local dir
  while read -r dir; do
    (cd "$dir" && setsid nohup ./run.sh >run.log 2>&1 &)
  done < <(box_runners)
  local deadline=$((SECONDS + 120))
  while ((SECONDS < deadline)); do
    (($(box_count) > 0)) && return
    sleep 3
  done
  fail "the box runners did not come back"
}

# Pushes the commit and returns its run once it has finished.
finish() {
  local sha id
  sha=$(push "$@")
  id=$(run_of "$sha")
  wait_for "$id"
  echo "$id"
}

cold() {
  local id jobs box overflow
  log info "scenario" name Cold
  id=$(finish "Cold" --force)
  jobs=$(jobs_of "$id")
  box=$(shards_on "$jobs" box)
  overflow=$(shards_on "$jobs" overflow)
  expect "Check passes" test "$(conclusion "$id")" = success
  expect "at most two shards on box" test "$box" -le 2
  expect "the rest on overflow" test "$overflow" -ge 1
}

warm() {
  local id jobs
  log info "scenario" name Warm
  id=$(finish "Warm")
  jobs=$(jobs_of "$id")
  expect "the run passes" test "$(conclusion "$id")" = success
  expect "no shard ran" test "$(shard_count "$jobs")" -eq 0
  expect "the gate was skipped" test "$(job_conclusion "$jobs" Check)" = skipped
  expect "a check named Check reports success or skipped" \
    test "$(api "commits/$(git_sandbox rev-parse HEAD)/check-runs" \
      --jq '[.check_runs[] | select(.name == "Check")][0].conclusion')" \
    != failure
}

box_offline_scenario() {
  local id jobs
  log info "scenario" name "Box offline"
  box_offline
  touch_source box-offline packages/ui/src/link/index.tsx
  id=$(finish "Box offline")
  jobs=$(jobs_of "$id")
  expect "the run passes" test "$(conclusion "$id")" = success
  expect "no shard on box" test "$(shards_on "$jobs" box)" -eq 0
  expect "shards on overflow" test "$(shards_on "$jobs" overflow)" -ge 1
  box_online
}

broken() {
  local id jobs check annotations
  log info "scenario" name Broken
  touch_source broken packages/logger/src/index.ts
  : >"$work/.e2e-fail"
  id=$(finish "Broken")
  jobs=$(jobs_of "$id")
  expect "the run did not pass" test "$(conclusion "$id")" != success
  expect "Check failed" test "$(job_conclusion "$jobs" Check)" = failure
  check=$(job_field "$jobs" Check id)
  annotations=$(api "check-runs/$check/annotations" --jq '.[].message')
  expect "Check names the failed task" \
    grep -q '@repo/logger#test' <<<"$annotations"
  rm -f "$work/.e2e-fail"
}

weighed() {
  local id plan
  log info "scenario" name Weighed
  jq '.globalEnv += ["E2E_WEIGHED"]' "$work/turbo.json" >"$work/turbo.json.new"
  mv "$work/turbo.json.new" "$work/turbo.json"
  id=$(finish "Weighed")
  plan=$(plan_json "$id")
  expect "the run passes" test "$(conclusion "$id")" = success
  expect "the plan planned tasks" jq -e '.tasks | length > 0' <<<"$plan"
  expect "no task's weight is a fallback" \
    jq -e '[.tasks[] | select(.cache == "miss") | .weight.source]
      | all(. != "fallback")' <<<"$plan"
}

deferred() {
  local first second first_id second_id jobs plan
  log info "scenario" name Deferred
  touch_source deferred-a packages/ui/src/link/index.tsx
  touch_source deferred-a packages/logger/src/index.ts
  : >"$work/.e2e-fail"
  first=$(push "Deferred, first")
  first_id=$(run_of "$first")
  # The second push lands while the first run is in flight, and doesn't fail.
  rm -f "$work/.e2e-fail"
  touch_source deferred-b apps/api/src/index.ts
  second=$(push "Deferred, second")
  second_id=$(run_of "$second")
  wait_for "$first_id"
  wait_for "$second_id"
  jobs=$(jobs_of "$second_id")
  plan=$(plan_json "$second_id")
  expect "the first run failed" test "$(conclusion "$first_id")" != success
  expect "the second plan left tasks to the first" \
    jq -e '.skipped.deferred > 0' <<<"$plan"
  expect "the second run's left matrices ran" \
    test "$(left_count "$jobs")" -ge 1
  expect "the second run passes" test "$(conclusion "$second_id")" = success
}

assemble
cold
warm
box_offline_scenario
broken
weighed
deferred
log info "all scenarios passed"
