{
  config,
  lib,
  flake-parts-lib,
  ...
}:
let
  inherit (lib) mkOption types;
  inherit (config) cargo;
  root = ../..;
  rootLock = root + "/Cargo.lock";
  optional = path: lib.fileset.maybeMissing (root + "/${path}");
in
{
  options.perSystem = flake-parts-lib.mkPerSystemOption {
    options.rust.workspace = mkOption {
      type = types.raw;
      readOnly = true;
      description = ''
        The whole workspace source for checks that run cargo itself, its
        manifests, and the registry crates of its lock.
      '';
    };
  };

  config.perSystem =
    { config, pkgs, ... }:
    let
      # What cargo reads to resolve, so source edits leave the checks cached.
      manifests = lib.fileset.toSource {
        inherit root;
        fileset = lib.fileset.unions (
          [
            (root + "/Cargo.toml")
            (root + "/Cargo.lock")
          ]
          ++ map (member: member.path + "/Cargo.toml") cargo.members
          ++ map optional [
            ".cargo/config.toml"
            "deny.toml"
          ]
        );
      };

      addPatched = config.scripts.executable {
        name = "add-patched";
        file = ./add-patched.sh;
      };

      entryPoints = toString (
        lib.concatMap (member: member.entryPoints) cargo.members
      );
    in
    {
      rust.workspace = {
        manifests = config.scripts.run {
          name = "turboshard-manifests";
          file = ./assemble-manifests.sh;
          runtimeInputs = [ addPatched ];
          args = [
            "${manifests}"
            "${rootLock}"
            "${config.packages.patched-turborepo}"
            "${config.packages.patched-crates}"
            entryPoints
          ];
        };

        # The registry crates of the lock, in a directory cargo can read.
        vendor = pkgs.rustPlatform.importCargoLock { lockFile = rootLock; };
      };
    };
}
