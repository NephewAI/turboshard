#!/usr/bin/env bash
# Points the build script metadata at the installed OUT_DIR; the tree is gone.
lib=$1

if [[ -f $lib/env ]]; then
  sed -i "s|$PWD/target/build|$lib/lib|g" "$lib/env"
fi
