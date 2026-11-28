{ config, lib, ... }:
let
  inherit (config.turboshard) coverageIgnores;
  newest = lib.last config.turboPins;
  # A crate with no library is a main.rs shim, which the gate skips.
  libraries = lib.filter (
    member: member.hasLibrary && lib.hasPrefix "crates/" member.directory
  ) config.cargo.members;
in
{
  perSystem =
    { config, pkgs, ... }:
    let
      inherit (config.rust) workspace;

      # One instrumented dependency build, shared by every crate's gate.
      instrumented = workspace.craneLib.buildDepsOnly (
        workspace.args
        // {
          src = null;
          dummySrc = workspace.dummySrcFor newest;
          pnameSuffix = "-deps-llvm-cov";
          doCheck = false;
          env = workspace.args.env // {
            CARGO_PROFILE = "coverage";
          };
          nativeBuildInputs = workspace.args.nativeBuildInputs ++ [
            pkgs.cargo-llvm-cov
          ];
          # The flags match the gate's, so cargo reuses what this builds.
          buildPhaseCargoCommand = lib.concatStringsSep " " [
            "cargoWithProfile llvm-cov test --no-report"
            "--locked --workspace --doctests"
          ];
        }
      );

      lcovFor =
        member:
        workspace.craneLib.cargoLlvmCov (
          workspace.args
          // {
            pnameSuffix = "-llvm-cov-${member.package.name}";
            cargoArtifacts = instrumented;
            nativeBuildInputs =
              workspace.args.nativeBuildInputs ++ workspace.testTools;
            env = workspace.args.env // workspace.testEnv // {
              CARGO_PROFILE = "coverage";
            };
            cargoExtraArgs = "--locked";
            cargoLlvmCovExtraArgs =
              lib.escapeShellArgs [
                "--package"
                member.package.name
                "--doctests"
                "--ignore-filename-regex"
                coverageIgnores
                "--lcov"
                "--output-path"
              ]
              + " $out";
          }
        );

      gateFor =
        member:
        config.scripts.run {
          name = "coverage-${member.package.name}";
          file = ./uncovered-lines.sh;
          args = [
            "${lcovFor member}"
            member.directory
          ];
        };
    in
    {
      # Each crate's own tests and doc tests run every line it holds.
      checks = lib.listToAttrs (
        map (member: {
          name = "coverage-${member.package.name}";
          value = gateFor member;
        }) libraries
      );
    };
}
