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
    let
      pinTurbo = config.scripts.executable {
        name = "pin-turbo";
        file = ./pin-turbo.sh;
        runtimeInputs = [
          (config.rustToolchainFor newest)
          config.packages.link-patched
          config.packages.edit-turbo
          config.packages.regenerate-cargo-nix
          pkgs.coreutils
          pkgs.curl
          pkgs.diffutils
          pkgs.findutils
          pkgs.git
          pkgs.gnugrep
          pkgs.gnupatch
          pkgs.gnused
          pkgs.gnutar
          pkgs.jq
          pkgs.nix
          pkgs.nodejs_24
          pkgs.pnpm
        ];
        runtimeEnv = {
          PATCHED_CRATES = "${config.packages.patched-crates}";
          TURBOREPO_GITHUB = turborepo.github;
          pnpm_config_manage_package_manager_versions = "false";
        };
      };
    in
    {
      # nix run .#pin-turbo -- 2.11.14 adds pins/2.11.14 from turbo's lock.
      apps.pin-turbo.program = lib.getExe pinTurbo;

      # Pins the latest release and reports whether to open a PR or an issue.
      apps.follow-turbo.program = lib.getExe (
        config.scripts.executable {
          name = "follow-turbo";
          file = ./follow-turbo.sh;
          runtimeInputs = [
            pinTurbo
            pkgs.coreutils
            pkgs.findutils
            pkgs.gh
            pkgs.git
            pkgs.nodejs_24
          ];
        }
      );
    };
}
