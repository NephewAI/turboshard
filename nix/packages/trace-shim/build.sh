#!/usr/bin/env bash
# Builds the shim and fails unless it loads on a glibc 2.34 host: a preload that
# needs a newer glibc than its process has is dropped by the loader, and the
# reads go unseen.
out=$1 source=$2 newest_allowed=GLIBC_2.34

mkdir -p "$out/lib"
library=$out/lib/trace-shim.so
"$CC" -shared -fPIC -O2 -U_FORTIFY_SOURCE -Wall -Wextra -Wno-unused-parameter \
  -o "$library" "$source/trace_shim.c"
patchelf --remove-rpath "$library"
"$STRIP" --strip-unneeded "$library"

versions=$("$OBJDUMP" -T "$library" | grep -o 'GLIBC_[0-9][0-9.]*' | sort -uV)
newest=$(tail -n 1 <<<"$versions")
highest=$(printf '%s\n' "$newest" "$newest_allowed" | sort -V | tail -n 1)
if [[ $highest != "$newest_allowed" ]]; then
  gum log --structured --level error -- "the shim needs a newer glibc" \
    needs "$newest" allowed "$newest_allowed"
  exit 1
fi
if "$READELF" -d "$library" | grep -qE 'RPATH|RUNPATH'; then
  gum log --structured --level error -- "the shim names a library path"
  exit 1
fi
