{ lib, ... }:
let
  inherit (lib) mkOption types;
  root = ../..;
  manifest = lib.importTOML (root + "/Cargo.toml");
  cargoConfig = lib.importTOML (root + "/.cargo/config.toml");

  # A cargo [env] entry is a string or a table with a value.
  envValue = entry: if lib.isAttrs entry then entry.value else entry;

  # Expands "dir/*" globs and literal paths from workspace.members.
  expandMember =
    pattern:
    if lib.hasSuffix "/*" pattern then
      let
        parent = lib.removeSuffix "/*" pattern;
      in
      lib.pipe (root + "/${parent}") [
        builtins.readDir
        (lib.filterAttrs (_: kind: kind == "directory"))
        builtins.attrNames
        (map (name: "${parent}/${name}"))
      ]
    else
      [ pattern ];

  # Entry points cargo finds by convention, relative to a member directory.
  entryPointPattern =
    "(build\\.rs|src/(lib|main)\\.rs"
    + "|src/bin/[^/]+(\\.rs|/main\\.rs)"
    + "|(tests|examples|benches)/[^/]+(\\.rs|/main\\.rs))";

  workspaceLints = manifest.workspace.lints;

  mkMember =
    directory:
    let
      path = root + "/${directory}";
      member = lib.importTOML (path + "/Cargo.toml");
      lints = member.lints or { };
      declared = lib.concatMap (kind: member.${kind} or [ ]) [
        "bin"
        "test"
        "example"
        "bench"
      ];
      isTestPath =
        file: type:
        let
          name = baseNameOf file;
          isDir = type == "directory";
          isTarget = lib.elem (lib.removePrefix "${toString path}/" file) [
            "examples"
            "benches"
          ];
        in
        lib.hasSuffix "_tests.rs" name
        || isDir && (name == "tests" || lib.hasSuffix "_tests" name)
        || isDir && isTarget;
      mainRsExists = builtins.pathExists (path + "/src/main.rs");
    in
    {
      inherit directory path;
      manifest = member;
      package =
        member.package
        // lib.filterAttrs (
          field: _: member.package.${field}.workspace or false
        ) manifest.workspace.package;
      name = member.package.name;
      # The example targets, which crate2nix leaves out of its binaries.
      examples = lib.pipe (path + "/examples") [
        (dir: if builtins.pathExists dir then builtins.readDir dir else { })
        (lib.filterAttrs (n: k: k == "regular" && lib.hasSuffix ".rs" n))
        builtins.attrNames
        (map (file: {
          name = lib.removeSuffix ".rs" file;
          path = "examples/${file}";
        }))
      ];
      lints = if lints.workspace or false then workspaceLints else lints;
      hasLibrary = builtins.pathExists (path + "/src/lib.rs");
      crateName = lib.replaceStrings [ "-" ] [ "_" ] (
        member.lib.name or member.package.name
      );
      binaries =
        lib.optional mainRsExists member.package.name
        ++ map (bin: bin.name) (member.bin or [ ]);
      # The target files cargo needs to exist, for metadata without sources.
      entryPoints =
        lib.pipe path [
          (lib.fileset.fileFilter (file: file.hasExt "rs"))
          lib.fileset.toList
          (map (file: lib.removePrefix "./" (lib.path.removePrefix path file)))
          (lib.filter (file: builtins.match entryPointPattern file != null))
          (map (file: "${directory}/${file}"))
        ]
        ++ map (target: "${directory}/${target.path}") (
          lib.filter (target: target ? path) declared
        );
      # Files only the tests read, which the dependents' builds leave out.
      testFiles = lib.fileset.difference path (
        lib.fileset.fromSource (
          lib.cleanSourceWith {
            src = path;
            filter = file: type: !(isTestPath file type);
          }
        )
      );
    };
in
{
  options.cargo = {
    package = mkOption {
      type = types.attrs;
      readOnly = true;
      description = "The workspace.package table of the root Cargo.toml.";
    };
    env = mkOption {
      type = types.attrsOf types.str;
      readOnly = true;
      description = "The [env] table of .cargo/config.toml, for tests.";
    };
    members = mkOption {
      type = types.listOf types.attrs;
      readOnly = true;
      description = ''
        Workspace members: name, directory, path, package, lints, entry points
        and the files only their tests read.
      '';
    };
  };

  config.cargo = {
    inherit (manifest.workspace) package;
    env = lib.mapAttrs (_: envValue) cargoConfig.env;
    members = lib.pipe manifest.workspace.members [
      (lib.concatMap expandMember)
      (map mkMember)
    ];
  };
}
