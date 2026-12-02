{ config, lib, ... }:
let
  newest = lib.last config.turboPins;
  inherit (config.turboshard) armTarget;
  root = ../../..;
  hasGenerator = builtins.pathExists (
    root + "/crates/turboshard/examples/generate.rs"
  );
in
{
  perSystem =
    { config, system, ... }:
    let
      inherit (config.rust) workspace;

      # The schema and the Pkl package, which the config example writes.
      generated = workspace.craneLib.mkCargoDerivation (
        workspace.args
        // {
          pnameSuffix = "-generated";
          cargoArtifacts = workspace.artifacts;
          doInstallCargoArtifacts = false;
          buildPhaseCargoCommand = lib.concatStringsSep " " [
            "mkdir $out && cargo run --release --locked"
            "--package turboshard --example generate -- $out"
          ];
          installPhaseCommand = "true";
        }
      );
      # x86_64-linux also cross compiles arm64, as StarSling runs only x64.
      binaries =
        {
          x86_64-linux = [
            {
              name = "linux-x64";
              build = config.turboshardFor newest;
            }
            {
              name = "linux-arm64";
              build = config.turboshardCrossFor armTarget newest;
            }
          ];
        }
        .${system} or [ ];
    in
    {
      # The files of the repository that lists the action.
      packages.action = config.scripts.run {
        name = "turboshard-action";
        file = ./assemble.sh;
        args = [
          "${config.turboshardFor newest}/share/action/action.yml"
          "${root + "/action/index.ts"}"
          "${root + "/action/README.md"}"
          "${config.packages.expressions-helper}"
          (lib.optionalString hasGenerator "${generated}")
        ]
        ++ lib.concatMap (binary: [
          binary.name
          (lib.getExe binary.build)
        ]) binaries;
      };
    };
}
