#!/usr/bin/env bash
# Installs the turboshard build for this runner and turbo pin, then prints
# its path.
set -euo pipefail

VERSION=1.0.0

if [[ -n ${TURBOSHARD_RELEASES:-} ]]; then
  # A test server, which may speak plain http.
  RELEASES=$TURBOSHARD_RELEASES
  protocols='=http,https'
else
  RELEASES=https://github.com/nephewai/turboshard-src/releases/download
  protocols='=https'
fi

archive=
partial=
trap 'rm -f "$archive" "$partial"' EXIT

fail() {
  local message=$1
  message=${message//'%'/%25}
  message=${message//$'\r'/%0D}
  message=${message//$'\n'/%0A}
  printf '::error title=turboshard::%s\n' "$message"
  exit 1
}

choose_target() {
  case "$1-$2" in
  Linux-X64) target=linux-x64-musl ;;
  Linux-ARM64) target=linux-arm64-musl ;;
  *) fail "no turboshard build for $1 $2; v1 runs on Linux x64 and arm64" ;;
  esac
}

# The exact turbo version the repository pins, or nothing for a range.
pinned_turbo() {
  local manifest=${GITHUB_WORKSPACE:-.}/package.json
  [[ -f $manifest ]] || return 0
  jq -r '(.devDependencies.turbo // .dependencies.turbo // empty)
    | select(type == "string" and test("^[0-9]+\\.[0-9]+\\.[0-9]+$"))' \
    "$manifest"
}

has_build() {
  jq -e --arg key "$1" 'has($key)' "$checksums" >/dev/null
}

newest_build() {
  jq -r --arg v "$VERSION" --arg target "$1" 'keys[] |
    select(startswith($v + "+") and endswith("-" + $target))' \
    "$checksums" | sort -V | tail -n 1
}

# A build's recorded SHA-256, of its archive (gz) or its binary (bin).
checksum_of() {
  jq -r --arg key "$1" --arg field "$2" '.[$key][$field] // empty' "$checksums"
}

# Fails unless the file is the one the release recorded.
verify() {
  local key=$1 field=$2 file=$3 expected actual
  expected=$(checksum_of "$key" "$field")
  [[ -n $expected ]] || fail "checksums.json has no $field checksum for $key"
  actual=$(sha256sum "$file" | cut -d ' ' -f 1)
  [[ $actual == "$expected" ]] ||
    fail "turboshard-$key ($field): checksum $actual is not $expected"
}

# Downloads the archive and checks it, then checks the binary it holds
# and renames that into place.
install_build() {
  local key=$1 bin=$2
  archive=$(mktemp)
  curl --proto "$protocols" --tlsv1.2 --fail --silent --show-error \
    --location --retry 3 \
    --output "$archive" "$RELEASES/v$VERSION/turboshard-$key.gz" ||
    fail "downloading turboshard-$key failed"
  verify "$key" gz "$archive"
  mkdir -p "$(dirname "$bin")"
  partial=$(mktemp "$bin.XXXXXX")
  gzip --decompress --stdout "$archive" >"$partial"
  verify "$key" bin "$partial"
  chmod 755 "$partial"
  mv -f "$partial" "$bin"
}

# A run step has nothing to run without its matrix entry. The message holds
# no expression, which the runner would expand inside this script.
require_shard() {
  local command=${INPUT_COMMAND:-} shard=${INPUT_SHARD:-}
  command=${command//[[:space:]]/}
  shard=${shard//[[:space:]]/}
  if [[ $command == run && -z $shard ]]; then
    fail "command: run needs the shard input, the job's matrix as JSON"
  fi
}

require_shard

if [[ -n ${TURBOSHARD_BIN:-} ]]; then
  bin=$TURBOSHARD_BIN
else
  command -v jq >/dev/null || fail "jq is not installed on this runner"
  choose_target "${RUNNER_OS:-}" "${RUNNER_ARCH:-}"
  action=${GITHUB_ACTION_PATH:-$(dirname "${BASH_SOURCE[0]}")}
  checksums=$action/checksums.json
  [[ -f $checksums ]] || fail "checksums.json is missing beside the action"
  turbo=$(pinned_turbo 2>/dev/null) || fail "package.json isn't valid JSON"
  key=${turbo:+$VERSION+turbo.$turbo-$target}
  if [[ -z $key ]] || ! has_build "$key"; then
    # A range, or no build for this pin: take the newest, which will refuse.
    key=$(newest_build "$target")
    [[ -n $key ]] || fail "checksums.json has no build for $target"
    printf '::warning title=turboshard::no build for turbo %s; using the newest\n' \
      "${turbo:-range}"
  fi
  cache=${RUNNER_TOOL_CACHE:?RUNNER_TOOL_CACHE is not set}
  bin=$cache/turboshard/$key/turboshard
  [[ -x $bin ]] || install_build "$key" "$bin"
  # Cached or just installed, it must be the binary the release recorded.
  verify "$key" bin "$bin"
fi

printf '%s\n' "$bin"
