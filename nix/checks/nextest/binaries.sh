#!/usr/bin/env bash
# Writes nextest's reuse-build description of a member's crate2nix test
# binaries.
metadata=$1 tests=$2 target=$3

jq -n -f "$PROGRAM" \
  --arg member "$MEMBER" \
  --arg crate "$CRATE" \
  --argjson bins "$BINARIES" \
  --arg target "$target" \
  --arg triple "$TRIPLE" \
  --arg libdir "$LIBDIR" \
  --slurpfile metadata "$metadata" \
  --args "$tests"/tests/*
