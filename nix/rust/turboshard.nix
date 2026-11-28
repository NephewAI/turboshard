{
  config,
  lib,
  flake-parts-lib,
  ...
}:
let
  inherit (lib) mkOption types;
  inherit (config) turboPins;
  newest = lib.last turboPins;
  inherit (config.turboshard) armTarget;
  attrName =
    version: "turboshard-turbo-${lib.replaceStrings [ "." ] [ "_" ] version}";
  envName = target: lib.replaceStrings [ "-" ] [ "_" ] target;
in
{
  options.perSystem = flake-parts-lib.mkPerSystemOption {
    options = {
      turboshardFor = mkOption {
        type = types.functionTo types.package;
        readOnly = true;
        description = "The static release binary built against one turbo pin.";
      };
      turboshardCrossFor = mkOption {
        type = types.functionTo (types.functionTo types.package);
        readOnly = true;
        description = ''
          A Rust target, then a turbo pin, to the static release binary cross
          compiled for that target.
        '';
      };
    };
  };

  config.perSystem =
    { config, pkgs, ... }:
    let
      inherit (pkgs.stdenv) hostPlatform;
      inherit (config.rust) workspace;
      static = pkgs.pkgsStatic.stdenv;

      # A static build for a target, with its C compiler for the C crates.
      staticEnv = target: cc: {
        CARGO_BUILD_TARGET = target;
        # RUSTFLAGS beats the other flag settings, so it holds both flags.
        RUSTFLAGS = "${workspace.wildFlag} -C target-feature=+crt-static";
        "CC_${envName target}" = "${cc}/bin/${cc.targetPrefix}cc";
        "CARGO_TARGET_${lib.toUpper (envName target)}_LINKER" =
          "${cc}/bin/${cc.targetPrefix}cc";
      };

      argsFor =
        pin: extra:
        let
          base = workspace.argsFor pin;
        in
        base
        // {
          pname = "turboshard";
          cargoToml = ../../crates/turboshard/Cargo.toml;
          cargoExtraArgs = "--locked --package turboshard";
          # The checks run the tests, on the host target.
          doCheck = false;
          env = base.env // extra;
        }
        // lib.optionalAttrs hostPlatform.isDarwin {
          # As turborepo's .cargo/config.toml sets it.
          MACOSX_DEPLOYMENT_TARGET = "11.0";
        };

      buildFor =
        pin: extra:
        let
          craneLib = config.craneLibFor pin;
          args = argsFor pin extra;
        in
        craneLib.buildPackage (
          args
          // {
            # About 534 crates, built once per pin and target, then cached.
            cargoArtifacts = craneLib.buildDepsOnly (
              args
              // {
                src = null;
                dummySrc = workspace.dummySrcFor pin;
              }
            );
            # The ghactions derive writes action.yml while this crate compiles.
            postInstall = lib.concatStringsSep " " [
              "install -D action/action.yml"
              "$out/share/action/action.yml"
            ];
            passthru = { inherit pin; };
            meta = {
              description = "Plan Turborepo tasks into GitHub Actions shards";
              homepage = "https://github.com/nephewai/turboshard";
              license = lib.licenses.mit;
              mainProgram = "turboshard";
            };
          }
        );

      crossCompilers.${armTarget} =
        pkgs.pkgsCross.aarch64-multiplatform-musl.stdenv.cc;

      hostEnv = lib.optionalAttrs hostPlatform.isLinux (
        staticEnv config.staticTarget static.cc
      );

      built = lib.listToAttrs (
        map (pin: {
          name = attrName pin.version;
          value = config.turboshardFor pin;
        }) turboPins
      );
    in
    {
      turboshardFor = pin: buildFor pin hostEnv;

      turboshardCrossFor =
        target: pin: buildFor pin (staticEnv target crossCompilers.${target});

      packages =
        built
        // {
          default = built.${attrName newest.version};
        }
        // lib.optionalAttrs hostPlatform.isLinux {
          turboshard-linux-arm64 = config.turboshardCrossFor armTarget newest;
        };
    };
}
