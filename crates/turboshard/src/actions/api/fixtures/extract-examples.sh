#!/usr/bin/env bash
# Usage: extract-examples.sh <spec-file> <output-directory>. Writes the example
# response of each operation turboshard lists or reads.
spec=${1:?usage: extract-examples.sh <spec-file> <output-directory>}
out=${2:?missing output directory}

extract() {
  local name=$1 path=$2 method=$3 status=$4
  jq --arg path "$path" --arg method "$method" --arg status "$status" '
    . as $root
    | .paths[$path][$method].responses[$status].content["application/json"]
      .examples.default
    | if has("$ref")
      then (.["$ref"] | ltrimstr("#/") | split("/") | . as $at | $root | getpath($at))
      else . end
    | .value' "$spec" >"$out/$name.json"
}

mkdir -p "$out"
extract runner-groups /orgs/{org}/actions/runner-groups get 200
extract runners-in-group \
  /orgs/{org}/actions/runner-groups/{runner_group_id}/runners get 200
extract runners-for-org /orgs/{org}/actions/runners get 200
extract runners-for-repo /repos/{owner}/{repo}/actions/runners get 200
extract workflow-runs /repos/{owner}/{repo}/actions/runs get 200
extract workflow-run /repos/{owner}/{repo}/actions/runs/{run_id} get 200
