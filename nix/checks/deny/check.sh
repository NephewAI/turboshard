#!/usr/bin/env bash
# Runs cargo-deny's licenses and sources checks against the vendored lock.
out=$1 source=$2 vendor=$3

export CARGO_HOME=$PWD/cargo-home
mkdir -p "$CARGO_HOME"
cat >"$CARGO_HOME/config.toml" <<TOML
[source.crates-io]
replace-with = "vendored-sources"

[source.vendored-sources]
directory = "$vendor"
TOML
cp -r "$source" work
chmod -R u+w work
cd work || exit
cargo deny --locked --offline check licenses sources
touch "$out"
