#!/usr/bin/env bash
# Lays out the expression helper beside the node_modules it runs on: Node strips
# the helper's types, so the type packages, declarations, source maps and docs
# stay behind, and every licence stays.
out=$1 modules=$2 script=$3

mkdir -p "$out"
cp -rL "$modules" "$out/node_modules"
chmod -R u+w "$out/node_modules"
cd "$out/node_modules" || exit 1
rm -rf @types undici-types undici/docs undici/types undici/scripts
find . -type f \( -name '*.d.ts' -o -name '*.d.mts' -o -name '*.d.cts' \
  -o -name '*.map' -o -name '*.tsbuildinfo' -o -name '.gitkeep' \
  -o -iname 'README*' -o -iname 'CHANGELOG*' \) -delete
cp "$script" "$out/expressions.ts"
