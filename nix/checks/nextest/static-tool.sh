#!/usr/bin/env bash
# Installs a static busybox as the one program that the recorder tests run.
out=$1 busybox=$2

install -D "$busybox/bin/busybox" "$out/bin/static-busybox"
