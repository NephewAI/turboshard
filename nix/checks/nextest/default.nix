{
  perSystem =
    { config, pkgs, ... }:
    let
      inherit (config.rust) workspace;
    in
    {
      # Every property, with bolero's seed from .cargo/config.toml.
      checks.nextest = workspace.craneLib.cargoNextest (
        workspace.args
        // {
          cargoArtifacts = workspace.artifacts;
          cargoNextestExtraArgs = "--profile ci --no-tests pass --color never";
          # httpmock servers load native roots; the sandbox has none.
          env = workspace.args.env // {
            RUST_BACKTRACE = "1";
            SSL_CERT_FILE = "${pkgs.cacert}/etc/ssl/certs/ca-bundle.crt";
          };
        }
      );
    };
}
