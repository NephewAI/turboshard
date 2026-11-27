{ config, lib, ... }:
let
  newest = lib.last config.turboPins;
  root = ../../..;
  crate = root + "/crates/turboshard-e2e-cache";
  present = builtins.pathExists (crate + "/Cargo.toml");
in
{
  perSystem =
    { config, ... }:
    let
      inherit (config.rust) workspace;

      args = workspace.args // {
        pname = "turboshard-e2e-cache";
        cargoToml = crate + "/Cargo.toml";
        cargoExtraArgs = "--locked --package turboshard-e2e-cache";
        doCheck = false;
      };

      built = workspace.craneLib.buildPackage (
        args
        // {
          cargoArtifacts = workspace.craneLib.buildDepsOnly (
            args
            // {
              src = null;
              dummySrc = workspace.dummySrcFor newest;
            }
          );
          meta.mainProgram = "turboshard-e2e-cache";
        }
      );

      missing = config.scripts.run {
        name = "turboshard-e2e-cache-missing";
        file = ./missing.sh;
      };
    in
    {
      # The remote cache the end-to-end tests run turbo against.
      packages.e2e-cache = if present then built else missing;
    };
}
