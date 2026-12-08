_: {
  perSystem =
    { config, pkgs, ... }:
    let
      inherit (config.rust) workspace;
    in
    {
      # Licenses and sources; the crate bans live in workspace-dependencies.
      checks.deny = config.scripts.run {
        name = "deny";
        file = ./check.sh;
        runtimeInputs = [
          config.rustToolchain
          pkgs.cargo-deny
        ];
        args = [
          "${workspace.manifests}"
          "${workspace.vendor}"
        ];
      };
    };
}
