#!/usr/bin/env bash
# Prints lcov; grcov exports each object alone, so no stub hides a run.
read -ra ignored <<<"$IGNORE"
log=$(mktemp)
# Derive macros attribute generated code to the attribute, so grcov skips it.
grcov "$1" --binary-path "$2" --llvm-path "$LLVM_BIN" \
  --log "$log" --log-level WARN \
  --output-type lcov --sort-output-types lcov \
  --prefix-dir "$SOURCE_ROOT/" --source-dir "$SOURCES" \
  --ignore '/**' "${ignored[@]/#/--ignore=}" \
  --excl-start '^\s*#\[derive\(' \
  --excl-stop '^\s*(#|/|\$|(pub|struct|enum|union)\b)'
# grcov only warns when an export fails; only objects without coverage may.
failed=$(grep -c "Suppressing error" "$log" || true)
uninstrumented=$(grep -c "no coverage data found" "$log" || true)
if ((failed != uninstrumented)); then
  gum log --structured --level error -- "llvm-cov failed on an object" \
    log "$(cat "$log")"
  exit 1
fi
