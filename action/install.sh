#!/usr/bin/env bash
# Installs the turboshard build for this runner and the repository's turbo, then runs it.
set -euo pipefail

VERSION=1.0.0
RELEASES=${TURBOSHARD_RELEASES:-https://github.com/nephewai/turboshard-src/releases/download}

# The runner evaluates the expression into the script text; the heredoc keeps it one literal.
inputs=$(
	cat <<'TURBOSHARD_INPUTS_END'
${{ toJSON(inputs) }}
TURBOSHARD_INPUTS_END
)
export TURBOSHARD_INPUTS="$inputs"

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
	sed -n 's/.*"turbo"[[:space:]]*:[[:space:]]*"\([0-9][0-9]*\.[0-9][0-9]*\.[0-9][0-9]*\)".*/\1/p' "$manifest" | head -n 1
}

has_build() {
	grep -q "\"$1\"[[:space:]]*:" "$checksums"
}

newest_build() {
	grep -o "\"[^\"]*-$1\"[[:space:]]*:" "$checksums" | sed 's/"\(.*\)".*/\1/' | sort -V | tail -n 1
}

checksum_of() {
	sed -n "s/.*\"$1\"[[:space:]]*:[[:space:]]*\"\([0-9a-f]*\)\".*/\1/p" "$checksums" | head -n 1
}

# Downloads the build, checks its SHA-256, and renames it into place in one step.
install_build() {
	local key=$1 bin=$2 expected actual
	expected=$(checksum_of "$key")
	[[ -n $expected ]] || fail "checksums.json has no checksum for $key"
	archive=$(mktemp)
	trap 'rm -f "$archive"' EXIT
	curl --fail --silent --show-error --location --retry 3 \
		--output "$archive" "$RELEASES/v$VERSION/turboshard-$key.gz" ||
		fail "downloading turboshard-$key failed"
	actual=$(sha256sum "$archive" | cut -d ' ' -f 1)
	[[ $actual == "$expected" ]] || fail "turboshard-$key: checksum $actual is not $expected"
	mkdir -p "$(dirname "$bin")"
	gzip --decompress --stdout "$archive" >"$bin.partial"
	chmod 755 "$bin.partial"
	mv -f "$bin.partial" "$bin"
}

if [[ -n ${TURBOSHARD_BIN:-} ]]; then
	bin=$TURBOSHARD_BIN
else
	choose_target "${RUNNER_OS:-}" "${RUNNER_ARCH:-}"
	checksums=${GITHUB_ACTION_PATH:-$(dirname "${BASH_SOURCE[0]}")}/checksums.json
	[[ -f $checksums ]] || fail "checksums.json is missing beside the action"
	turbo=$(pinned_turbo)
	key=${turbo:+$VERSION+turbo.$turbo-$target}
	if [[ -z $key ]] || ! has_build "$key"; then
		# A range, or no build for this pin: take the newest, whose version guard fails.
		key=$(newest_build "$target")
		[[ -n $key ]] || fail "checksums.json has no build for $target"
		export TURBOSHARD_NO_MATCHING_BUILD=${turbo:-range}
	fi
	bin=${RUNNER_TOOL_CACHE:?RUNNER_TOOL_CACHE is not set}/turboshard/$key/turboshard
	[[ -x $bin ]] || install_build "$key" "$bin"
fi

# No arguments: the binary reads its inputs from the environment.
"$bin"
