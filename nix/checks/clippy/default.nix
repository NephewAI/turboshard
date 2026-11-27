{
  perSystem =
    { config, ... }:
    let
      inherit (config.rust) workspace;
    in
    {
      # The workspace lints at deny, tests included.
      checks.clippy = workspace.craneLib.cargoClippy (
        workspace.args
        // {
          cargoArtifacts = workspace.artifacts;
          cargoClippyExtraArgs = "--all-targets --no-deps -- -D warnings";
        }
      );
    };
}
