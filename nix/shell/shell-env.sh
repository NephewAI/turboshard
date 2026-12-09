# shellcheck shell=bash
# Runs at every shell start, so HOME is the developer's own.
export KACHE_CACHE_DIR="$HOME/.cache/kache"
# Every checkout and worktree shares one build directory.
export CARGO_BUILD_BUILD_DIR="$HOME/.cache/turboshard-build"
dev-shell-hook
