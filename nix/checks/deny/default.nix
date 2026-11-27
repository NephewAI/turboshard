{
  perSystem =
    { config, ... }:
    let
      inherit (config.rust) workspace;
    in
    {
      # Licenses and sources; the crate bans live in workspace-dependencies.
      checks.deny = workspace.craneLib.cargoDeny (
        workspace.args
        // {
          cargoExtraArgs = "--locked";
          cargoDenyChecks = "licenses sources";
        }
      );
    };
}
