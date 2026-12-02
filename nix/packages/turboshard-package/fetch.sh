#!/usr/bin/env bash
# Downloads a Pkl package and its dependencies into a cache directory.
out=$1 package=$2

export HOME=$out
pkl download-package "$package" --cache-dir "$out"
