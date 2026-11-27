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

      everyCrate = config.scripts.executable {
        name = "every-crate-has-tests";
        file = ./every-crate.sh;
        runtimeInputs = [
          pkgs.cargo-nextest
          pkgs.gnugrep
          pkgs.jq
        ];
      };
    in
    {
      # Every property, with the seed from .cargo/config.toml; no test, no pass.
      checks.nextest = workspace.craneLib.cargoNextest (
        workspace.args
        // {
          cargoArtifacts = workspace.artifacts;
          cargoNextestExtraArgs = "--profile ci --no-tests fail --color never";
          nativeBuildInputs =
            workspace.args.nativeBuildInputs ++ workspace.testTools;
          postCheck = lib.getExe everyCrate;
          env =
            workspace.args.env
            // workspace.testEnv
            // {
              RUST_BACKTRACE = "1";

            };
        }
      );
    };
}
