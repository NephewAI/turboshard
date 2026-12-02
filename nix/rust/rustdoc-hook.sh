# shellcheck shell=bash
# Sourced after a library build: rustdoc with rustc's flags plus hook args.
lib_src=$LIB_PATH
if [[ ! -e $lib_src ]]; then
  lib_src=src/lib.rs
fi

read -ra flags <<<"$LIB_RUSTC_OPTS $LINK $EXTRA_LINK_ARGS \
$EXTRA_LINK_ARGS_LIB $BUILD_OUT_DIR $EXTRA_BUILD \
$EXTRA_FEATURES $EXTRA_RUSTC_FLAGS $EXTRA_LIB"
# A proc-macro crate builds as a shared object, but the flags name its rlib.
for index in "${!flags[@]}"; do
  shared=${flags[index]%.rlib}.so
  if [[ ${flags[index]} == "${CRATE_NAME//-/_}"=*.rlib &&
    -e ${shared#*=} ]]; then
    flags[index]=$shared
  fi
done
rustdoc -Z unstable-options "$lib_src" --crate-name "$CRATE_NAME" \
  -L dependency=target/deps "${flags[@]}" "$@"
