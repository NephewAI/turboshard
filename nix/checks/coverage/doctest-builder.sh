# shellcheck shell=bash
args=("$@")
for index in "${!args[@]}"; do
  if [[ ${args[index]} == -o ]]; then
    LLVM_PROFILE_FILE=$(dirname "${args[index + 1]}")/compiler-%p-%m.profraw
    export LLVM_PROFILE_FILE
  fi
done
exec rustc "$@"
