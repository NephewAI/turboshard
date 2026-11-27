# Lists workspace crates with no entry in the allowed list, and dependencies
# that are banned or outside the crate's allowed list, as tab-separated fields.
.packages[]
| .name as $crate
| (
    (
      select(.manifest_path | test("/crates/[^/]+/Cargo\\.toml$"))
      | select($allowed | has($crate) | not)
      | [$crate, "-", "the crate has no entry in crateDependencies"]
      | @tsv
    ),
    (
      .dependencies[]
      | .name as $dependency
      | (
          (
            $banned[$dependency]
            | select(. != null)
            | "banned, use " + .instead
          ),
          (
            $allowed[$crate]
            | select(. != null and (index($dependency) | not))
            | "outside the crate's allowed list"
          )
        )
      | [$crate, $dependency, .]
      | @tsv
    )
  )
