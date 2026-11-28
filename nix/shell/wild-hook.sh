# shellcheck shell=bash
# Links dev shell builds with wild.
export RUSTFLAGS="-C link-arg=-fuse-ld=wild"
# rustdoc reads its own flags, so doc tests link with wild too.
export RUSTDOCFLAGS="-C link-arg=-fuse-ld=wild"
