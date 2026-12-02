# Describes crate2nix test binaries in nextest's reuse-build format, so
# nextest runs them without building.
($metadata[0].packages[] | select(.name == $member) | .id) as $package
| {
    "rust-build-meta": {
      "target-directory": $target,
      "build-directory": $target,
      "base-output-directories": ["debug"],
      "non-test-binaries": {},
      "build-script-out-dirs": {},
      "build-script-info": {},
      "linked-paths": [],
      "platforms": {
        "host": {
          "platform": {"triple": $triple, "target-features": "unknown"},
          "libdir": {"status": "available", "path": $libdir}
        },
        "targets": []
      },
      "target-platforms": [{"triple": $triple, "target-features": "unknown"}],
      "target-platform": null
    },
    "rust-binaries": (
      $ARGS.positional
      | map(
          (split("/") | last) as $file
          | (
              if ($file | test("^" + $crate + "-[0-9a-f]+$")) then
                {kind: "lib", id: $member}
              elif ($bins | index($file)) then
                {kind: "bin", id: "\($member)::bin/\($file)"}
              else
                {kind: "test", id: "\($member)::\($file)"}
              end
            ) as $binary
          | {
              key: $binary.id,
              value: {
                "binary-id": $binary.id,
                "binary-name": $file,
                "package-id": $package,
                "kind": $binary.kind,
                "binary-path": .,
                "build-platform": "target"
              }
            }
        )
      | from_entries
    )
  }
