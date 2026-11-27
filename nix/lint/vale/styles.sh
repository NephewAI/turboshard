#!/usr/bin/env bash
out=$1 source=$2 vocab=$3

mkdir -p "$out/share/vale/styles/config/vocabularies"
cp -r "$source/styles/Slop" "$source/styles/STE" "$out/share/vale/styles/"
cp -r "$vocab/." "$out/share/vale/styles/config/vocabularies/"
