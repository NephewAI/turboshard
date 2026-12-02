#!/usr/bin/env bash
# Writes the member's cargo metadata to "$1", stubbing its omitted files.
read -ra stubbed_files <<<"$ENTRY_POINTS"

for file in "${stubbed_files[@]}"; do
  if [[ ! -e $file ]]; then
    mkdir -p "$(dirname "$file")"
    touch "$file"
  fi
done

# Workspace packages only, so no dependency sources are needed.
cargo metadata --format-version 1 --no-deps --offline >"$1"
