{
  config,
  lib,
  flake-parts-lib,
  ...
}:
let
  inherit (lib) mkOption types;
  inherit (config) cargo;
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
        crane, the source and the dependency build for checks over the whole
        workspace, and the same pieces for any turbo pin.
      '';
    };
  };

  config.perSystem =
    { config, pkgs, ... }:
    let
      inherit (pkgs.stdenv) hostPlatform;
      wildFlag = "-C link-arg=-fuse-ld=wild";

      # The repository's own files; the vendored turborepo comes on top.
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

      addVendored = config.scripts.executable {
        name = "add-vendored";
        file = ./add-vendored.sh;
      };

      patched = config.packages.patched-crates;

      isNewest = pin: pin.version == newest.version;

      lockFor = pin: if isNewest pin then rootLock else pin.lock;

      # Another pin builds from the same files with its own lock and turbo.
      srcFor =
        pin:
        config.scripts.run {
          name = "turboshard-src-turbo-${pin.version}";
          file = ./assemble-source.sh;
          runtimeInputs = [ addVendored ];
          args = [
            "${repository}"
            "${lockFor pin}"
            "${config.turborepoFor pin}"
            "${patched}"
            "${config.turborepoTestDataFor pin}"
          ];
        };

      craneLib = config.craneLibFor newest;

      # Dependencies build from stubbed workspace crates and turbo's real ones.
      dummySrcFor =
        pin:
        craneLib.mkDummySrc {
          src = repository;
          cargoLock = lockFor pin;
          extraDummyScript = lib.concatStringsSep " " [
            (lib.getExe addVendored)
            "\$out"
            "${config.turborepoFor pin}"
            "${patched}"
            "${config.turborepoTestDataFor pin}"
          ];
        };

      argsFor = pin: {
        pname = "turboshard-workspace";
        inherit (cargo.package) version;
        src = srcFor pin;
        # crane reads names and descriptions from here, not the built source.
        cargoToml = root + "/Cargo.toml";
        # Read from the lock itself, so evaluation never builds the source.
        cargoVendorDir = craneLib.vendorCargoDeps { cargoLock = lockFor pin; };
        strictDeps = true;
        cargoExtraArgs = "--locked --workspace";
        # capnp for turborepo-hash's schemas; cmake for aws-lc-sys and zstd-sys.
        nativeBuildInputs = [
          pkgs.capnproto
          pkgs.cmake
        ]
        ++ lib.optional hostPlatform.isLinux pkgs.wild;
        # Every build links with wild; rustdoc reads its own flags.
        env =
          cargo.env
          // lib.optionalAttrs hostPlatform.isLinux {
            RUSTFLAGS = wildFlag;
            RUSTDOCFLAGS = wildFlag;
          };
      };

      args = argsFor newest;
    in
    {
      rust.workspace = {
        inherit
          craneLib
          args
          argsFor
          srcFor
          dummySrcFor
          wildFlag
          ;
        # httpmock servers load native roots, and the sandbox has none.
        testEnv.SSL_CERT_FILE = "${pkgs.cacert}/etc/ssl/certs/ca-bundle.crt";
        # The helper beside its node_modules, for the tests that evaluate.
        testEnv.TURBOSHARD_ACTION_DIR = "${config.packages.expressions-helper}";
        # The build inputs plus the tools the tests spawn.
        testInputs = args.nativeBuildInputs ++ [
          pkgs.curl
          pkgs.git
          pkgs.gzip
          pkgs.jq
          pkgs.nodejs_24
          pkgs.pnpm
        ];
        inherit (args) src;
        artifacts = craneLib.buildDepsOnly (
          args
          // {
            src = null;
            dummySrc = dummySrcFor newest;
          }
        );
      };
    };
}
