# Lists dependencies of workspace crates that are banned, or outside the crate's
# allowed list, as tab-separated fields.
.packages[]
| .name as $crate
| .dependencies[]
| .name as $dependency
| (
    ($banned[$dependency] | select(. != null) | "banned, use " + .instead),
    (
      $allowed[$crate]
      | select(. != null and (index($dependency) | not))
      | "outside the crate's allowed list"
    )
  )
| [$crate, $dependency, .]
| @tsv
