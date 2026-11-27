{
  perSystem =
    {
      config,
      lib,
      pkgs,
      ...
    }:
    let
      inherit (config.rust) workspace;

      # The two examples the check runs.
      examples = workspace.craneLib.mkCargoDerivation (
        workspace.args
        // {
          pnameSuffix = "-pkl-examples";
          cargoArtifacts = workspace.artifacts;
          doCheck = false;
          buildPhaseCargoCommand = lib.concatStringsSep " " [
            "cargoWithProfile build --locked -p turboshard"
            "--example generate --example load"
          ];
          installPhaseCommand = lib.concatStringsSep " " [
            "install -D -t $out/bin"
            "target/release/examples/generate"
            "target/release/examples/load"
          ];
        }
      );
    in
    {
      # The Pkl twins render through the package to what the YAML says.
      checks.pkl-package = config.scripts.run {
        name = "pkl-package";
        file = ./check.sh;
        runtimeInputs = [
          pkgs.diffutils
          pkgs.pkl
        ];
        args = [
          "${examples}/bin/generate"
          "${examples}/bin/load"
          "${../../../examples}"
        ];
      };
    };
}
