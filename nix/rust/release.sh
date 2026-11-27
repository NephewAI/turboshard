#!/usr/bin/env bash
# Gzips each binary without timestamps and writes its checksum.
out=$1
shift

mkdir -p "$out"
while (($# > 0)); do
  name=$1 binary=$2
  shift 2
  gzip -9 --no-name --stdout "$binary" >"$out/$name.gz"
  (cd "$out" && sha256sum "$name.gz" >"$name.gz.sha256")
  sum=$(sha256sum <"$binary" | cut -d ' ' -f 1)
  printf '%s  %s\n' "$sum" "$name" >"$out/$name.bin.sha256"
done
