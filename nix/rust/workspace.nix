{
  config,
  lib,
  flake-parts-lib,
  ...
}:
let
  inherit (lib) mkOption types;
  newest = lib.last config.turboPins;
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
        The whole workspace source for checks that run cargo itself, and the
        pieces to build it for any turbo pin.
      '';
    };
  };

  config.perSystem =
    { config, pkgs, ... }:
    let
      # The repository's own files; the patched paths come on top.
      repository = lib.fileset.toSource {
        inherit root;
        fileset = lib.fileset.unions (
          [
            (root + "/Cargo.toml")
            (root + "/Cargo.lock")
            (root + "/crates")
          ]
          ++ map optional [
            ".cargo"
            ".config"
            ".github/actions"
            "action"
            "examples"
            "clippy.toml"
            "deny.toml"
            "rustfmt.toml"
            "schema"
            "tests"
          ]
        );
      };

      addPatched = config.scripts.executable {
        name = "add-patched";
        file = ./add-patched.sh;
      };

      importLock = pkgs.rustPlatform.importCargoLock;

      isNewest = pin: pin.version == newest.version;

      lockFor = pin: if isNewest pin then rootLock else pin.lock;

      # Another pin builds from the same files with its own lock and turbo.
      srcFor =
        pin:
        config.scripts.run {
          name = "turboshard-src-turbo-${pin.version}";
          file = ./assemble-source.sh;
          runtimeInputs = [ addPatched ];
          args = [
            "${repository}"
            "${lockFor pin}"
            "${config.turborepoFor pin}"
            "${config.packages.patched-crates}"
          ];
        };
    in
    {
      rust.workspace = {
        inherit srcFor lockFor;
        src = srcFor newest;
        # The registry crates of a pin's lock, in a directory cargo can read.
        vendorFor = pin: importLock { lockFile = lockFor pin; };
      };
    };
}
