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

  mkMember = directory: {
    inherit directory;
    inherit (lib.importTOML (root + "/${directory}/Cargo.toml")) package;
    hasLibrary = builtins.pathExists (root + "/${directory}/src/lib.rs");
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
      description = "Workspace members: directory, package and hasLibrary.";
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
