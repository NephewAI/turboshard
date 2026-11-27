{
  perSystem =
    { config, pkgs, ... }:
    let
      inherit (config.rust) workspace;

      # The two examples the check runs, built over the workspace's dependencies.
      examples = workspace.craneLib.mkCargoDerivation (
        workspace.args
        // {
          pnameSuffix = "-pkl-examples";
          cargoArtifacts = workspace.artifacts;
          doCheck = false;
          buildPhaseCargoCommand = ''
            cargoWithProfile build --locked -p turboshard \
              --example generate --example load
          '';
          installPhaseCommand = ''
            mkdir -p "$out/bin"
            cp target/release/examples/generate target/release/examples/load "$out/bin/"
          '';
        }
      );
    in
    {
      # The Examples tab's configs, written in Pkl, render through the package
      # to what the YAML twins say, and turboshard's parser loads them.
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
