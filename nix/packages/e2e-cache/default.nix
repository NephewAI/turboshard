_:
let
  root = ../../..;
  crate = root + "/crates/turboshard-e2e-cache";
  present = builtins.pathExists (crate + "/Cargo.toml");
in
{
  perSystem =
    { config, ... }:
    let
      name = "turboshard-e2e-cache";
      built = (config.rust.buildMember { inherit name; }).overrideAttrs {
        meta.mainProgram = name;
      };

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
