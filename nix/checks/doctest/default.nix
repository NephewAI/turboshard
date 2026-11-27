{
  perSystem =
    { config, ... }:
    let
      inherit (config.rust) workspace;
    in
    {
      # Every doc example runs.
      checks.doctest = workspace.craneLib.cargoDocTest (
        workspace.args // { cargoArtifacts = workspace.artifacts; }
      );
    };
}
