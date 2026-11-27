#!/usr/bin/env bash
# Stands in for the e2e cache until its crate is in the tree.
gum log --structured --level error -- \
  "crates/turboshard-e2e-cache is not in this tree yet"
exit 1
