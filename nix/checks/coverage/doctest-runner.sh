# shellcheck shell=bash
LLVM_PROFILE_FILE=$(dirname "$1")/run-%p-%m.profraw
export LLVM_PROFILE_FILE
exec "$@"
