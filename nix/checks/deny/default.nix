{ config, lib, ... }:
let
  newest = lib.last config.turboPins;
in
{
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
          (config.rustToolchainFor newest)
          pkgs.cargo-deny
        ];
        args = [
          "${workspace.manifestsFor newest}"
          "${workspace.vendorFor newest}"
        ];
      };
    };
}
