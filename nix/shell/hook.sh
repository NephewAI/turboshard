#!/usr/bin/env bash
# Makes a fresh clone buildable: links the patched crates and vendors turbo.
root=$(git rev-parse --show-toplevel)

link-patched "$PATCHED_CRATES"
if [[ ! -d $root/vendor/turborepo/.git ]]; then
  vendor-turbo ||
    gum log --structured --level warn -- \
      "cargo needs vendor/turborepo; fix the error, then run" \
      run "nix run .#vendor-turbo"
fi
ln -sfn "$EXPRESSION_HELPER/node_modules" "$root/action/node_modules"
