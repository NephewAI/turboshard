# shellcheck shell=bash
# Runs at every shell start, so HOME is the developer's own.
export KACHE_CACHE_DIR="$HOME/.cache/kache"
dev-shell-hook
