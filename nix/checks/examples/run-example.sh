#!/usr/bin/env bash
# Runs an example's workflow under act on the host, with GitHub faked by a mock.
set -euo pipefail

out=$1
export HOME=$TMPDIR/home
mkdir -p "$HOME"
work=$TMPDIR/work
cp -r "$EXAMPLE_SOURCE" "$work"
chmod -R u+w "$work"
cd "$work"

# A scenario can lay its own files over the example's.
if [[ -n ${OVERLAY:-} ]]; then
  cp -rT "$OVERLAY" .
  chmod -R u+w .
fi

# A scenario edits its copy: one file, pattern and replacement per tab line.
apply_edits() {
  while IFS=$'\t' read -r file from to; do
    sed -i "s|$from|$to|" "$file"
  done <"$1"
}
[[ -z ${EDITS:-} ]] || apply_edits "$EDITS"

git init -q -b main
git remote add origin "https://github.com/$EXAMPLE_OWNER/example"
git add -A
git -c user.email=a@b -c user.name=n commit -qm init

mkdir "$TMPDIR/store"
tar --zstd -xf "$PNPM_STORE" -C "$TMPDIR/store"
chmod -R u+w "$TMPDIR/store"
export npm_config_store_dir=$TMPDIR/store npm_config_offline=true

tool_cache=$HOME/.cache/act/tool_cache
node_dir=$tool_cache/node/$NODE_VERSION/x64
mkdir -p "$node_dir"
ln -s "$NODE_BIN" "$node_dir/bin"
touch "$node_dir.complete"
export RUNNER_TOOL_CACHE=$tool_cache AGENT_TOOLSDIRECTORY=$tool_cache

if [[ -n $BROWSERS ]]; then
  # install wants a marker file in each browser's directory.
  for browser in "$BROWSERS"/*; do
    copy=$TMPDIR/browsers/${browser##*/}
    mkdir -p "$copy"
    cp -rs "$browser/." "$copy"
    touch "$copy/INSTALLATION_COMPLETE"
  done
  chmod -R u+w "$TMPDIR/browsers"
  export PLAYWRIGHT_BROWSERS_PATH=$TMPDIR/browsers
  export PLAYWRIGHT_SKIP_VALIDATE_HOST_REQUIREMENTS=true
  export PLAYWRIGHT_SKIP_BROWSER_GC=1
fi

port=18080
export MOCK_LOG=$TMPDIR/mock.log
node "$MOCK_SERVER" "$port" "$EXAMPLE_OWNER" "$MOCK_RUNNERS" \
  "${MOCK_RUNNER_STATUS:-online}" &
mock=$!
trap 'kill $mock' EXIT
api=http://127.0.0.1:$port
workflow=$EXAMPLE_OWNER/example/.github/workflows/ci.yml@refs/heads/main

read -ra host_labels <<<"$LABELS"
act_args=(
  push -W .github/workflows/ci.yml "${host_labels[@]}"
  --action-offline-mode
  --artifact-server-addr 127.0.0.1 --cache-server-addr 127.0.0.1
  --artifact-server-path "$TMPDIR/artifacts"
  --local-repository actions/checkout@v7.0.1="$CHECKOUT"
  --local-repository pnpm/action-setup@v6.1.1="$PNPM_SETUP"
  --local-repository actions/setup-node@v7.2.0="$SETUP_NODE"
  --local-repository nephewai/turboshard@v1="$ACTION"
  -s TURBO_TOKEN=act-turbo-token -s RUNNER_READ_TOKEN=act-runner-token
  --var TURBO_TEAMID=team
  --env GITHUB_WORKFLOW_REF="$workflow"
  --env GITHUB_API_URL="$api" --env TURBO_API="$api"
  --env RUNNER_TOOL_CACHE="$tool_cache"
  --env AGENT_TOOLSDIRECTORY="$tool_cache"
)

# Holds a file to expectations: a line must appear; ! must not; ~ is an extended
# regex; ^ must appear after the previous ^ line.
check_lines() {
  local file=$1 wanted=$2 after=0 found
  while IFS= read -r line; do
    case $line in
    "") ;;
    "~"*)
      grep -qE -- "${line#"~"}" "$file" || {
        gum log --level error -- "no match in $file: ${line#"~"}"
        exit 1
      }
      ;;
    "!"*)
      ! grep -qF -- "${line#!}" "$file" || {
        gum log --level error -- "unexpected in $file: ${line#!}"
        exit 1
      }
      ;;
    "^"*)
      rest=$(tail -n "+$((after + 1))" "$file")
      found=$(grep -nF -m1 -- "${line#^}" <<<"$rest") || {
        gum log --level error -- "not after the previous line: ${line#^}"
        exit 1
      }
      after=$((after + ${found%%:*}))
      ;;
    *)
      grep -qF -- "$line" "$file" || {
        gum log --level error -- "missing from $file: $line"
        exit 1
      }
      ;;
    esac
  done <"$wanted"
}

# Each line of the filters file is a jq filter true of the plan's matrices.
check_matrices() {
  local log=$1 filters=$2 matrices
  matrices=$(sed -n 's/.*::set-output:: matrices=//p' "$log" | head -1)
  while IFS= read -r filter; do
    [[ -z $filter ]] || jq -e "$filter" <<<"$matrices" >/dev/null || {
      gum log --level error -- "the matrices fail: $filter"
      exit 1
    }
  done <"$filters"
}

# Runs the workflow, then holds its log to the expectations file.
run_and_check() {
  local log=$1 wanted=$2 filters=${3:-} status=0
  : >"$MOCK_LOG"
  act "${act_args[@]}" 2>&1 | tee "$log" || status=$?

  if [[ -n ${EXPECT_FAILURE:-} ]]; then
    ((status != 0)) || {
      gum log --level error -- "act succeeded, but the workflow must fail"
      exit 1
    }
  else
    ((status == 0)) || exit "$status"
  fi

  check_lines "$log" "$wanted"
  [[ -z $filters ]] || check_matrices "$log" "$filters"
}

run_and_check "$TMPDIR/log" "$EXPECT" "${MATRIX_CHECKS:-}"
[[ -z ${EXPECT_MOCK:-} ]] || check_lines "$MOCK_LOG" "$EXPECT_MOCK"

# The mock now holds the first run's artifacts, so the second plan hits them.
if [[ -n ${EXPECT_SECOND:-} ]]; then
  if [[ -n ${EDITS_SECOND:-} ]]; then
    apply_edits "$EDITS_SECOND"
    git add -A
    git -c user.email=a@b -c user.name=n commit -qm second
  fi
  run_and_check "$TMPDIR/second-log" "$EXPECT_SECOND" \
    "${MATRIX_CHECKS_SECOND:-}"
  cp "$TMPDIR/second-log" "$TMPDIR/log.second"
fi

mkdir "$out"
cp "$TMPDIR"/log* "$out/"
