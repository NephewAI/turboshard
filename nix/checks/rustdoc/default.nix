{
  perSystem =
    { config, ... }:
    let
      inherit (config.rust) workspace;
    in
    {
      # The docs build, and a link to a missing item is an error.
      checks.rustdoc = workspace.craneLib.cargoDoc (
        workspace.args
        // {
          cargoArtifacts = workspace.artifacts;
          cargoDocExtraArgs = "--no-deps";
          env = workspace.args.env // {
            RUSTDOCFLAGS = "${
              workspace.args.env.RUSTDOCFLAGS or ""
            } -D rustdoc::broken_intra_doc_links";
          };
        }
      );
    };
}
