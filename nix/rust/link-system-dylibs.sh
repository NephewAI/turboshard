#!/usr/bin/env bash
# Leaves a macOS binary depending only on /usr/lib and /System: libiconv, the
# one store dylib Rust links, becomes the system's. The grep prints any other.
out=$1
system='^(/usr/lib/|/System/)'

for bin in "$out"/bin/*; do
  while read -r dep; do
    case $dep in
    /nix/store/*/libiconv.2.dylib)
      install_name_tool -change "$dep" /usr/lib/libiconv.2.dylib "$bin"
      ;;
    esac
  done < <(otool -L "$bin" | awk 'NR > 1 { print $1 }')
  if otool -L "$bin" | awk 'NR > 1 { print $1 }' | grep -Ev "$system"; then
    exit 1
  fi
done
