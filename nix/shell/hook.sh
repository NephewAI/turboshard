#!/usr/bin/env bash
# Makes a fresh clone buildable: links the patched crates and turbo.
root=$(git rev-parse --show-toplevel)

link-patched "$PATCHED_CRATES"
ln -sfn "$EXPRESSION_HELPER/node_modules" "$root/action/node_modules"
