#!/usr/bin/env bash
# Fails unless the shim loads on a glibc 2.34 host: a preload that needs a newer
# glibc than its process has is dropped by the loader, and the reads go unseen.
library=$1 newest_allowed=GLIBC_2.34

versions=$("${OBJDUMP:-objdump}" -T "$library" | grep -o 'GLIBC_[0-9][0-9.]*' | sort -uV)
newest=$(tail -n 1 <<<"$versions")
highest=$(printf '%s\n' "$newest" "$newest_allowed" | sort -V | tail -n 1)
if [[ $highest != "$newest_allowed" ]]; then
  echo "$library needs $newest, newer than $newest_allowed" >&2
  exit 1
fi

if "${READELF:-readelf}" -d "$library" | grep -E 'RPATH|RUNPATH'; then
  echo "$library names a library path" >&2
  exit 1
fi
