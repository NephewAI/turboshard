{ config, lib, ... }:
let
  inherit (config.turboshard) turborepo;
  newest = lib.last config.turboPins;
in
{
  perSystem =
    {
      config,
      lib,
      pkgs,
      ...
    }:
    {
      # nix run .#pin-turbo -- 2.11.14 adds pins/2.11.14 from turbo's lock.
      apps.pin-turbo.program = lib.getExe (
        config.scripts.executable {
          name = "pin-turbo";
          file = ./pin-turbo.sh;
          runtimeInputs = [
            (config.rustToolchainFor newest)
            config.packages.link-patched
            config.packages.vendor-turbo
            pkgs.coreutils
            pkgs.curl
            pkgs.git
            pkgs.gnugrep
            pkgs.jq
            pkgs.nix
          ];
          runtimeEnv = {
            PATCHED_CRATES = "${config.packages.patched-crates}";
            TURBOREPO_GITHUB = turborepo.github;
          };
        }
      );
    };
}
