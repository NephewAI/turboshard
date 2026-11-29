{ config, lib, ... }:
let
  newest = lib.last config.turboPins;
  root = ../../..;
  hasGenerator = builtins.pathExists (
    root + "/crates/turboshard/examples/generate.rs"
  );
in
{
  perSystem =
    { config, ... }:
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
    in
    {
      # The files of the repository that lists the action.
      packages.action = config.scripts.run {
        name = "turboshard-action";
        file = ./assemble.sh;
        args = [
          "${config.turboshardFor newest}/share/action/action.yml"
          "${root + "/action/index.js"}"
          "${root + "/action/install.sh"}"
          "${root + "/action/README.md"}"
          "${config.packages.expressions-helper}"
        ]
        ++ lib.optional hasGenerator "${generated}";
      };
    };
}
