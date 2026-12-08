{ config, ... }:
let
  inherit (config) turbo;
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
      bumpTurbo = config.scripts.executable {
        name = "bump-turbo";
        file = ./bump-turbo.sh;
        runtimeInputs = [
          config.rustToolchain
          config.packages.link-patched
          config.packages.regenerate-cargo-nix
          pkgs.coreutils
          pkgs.diffutils
          pkgs.findutils
          pkgs.git
          pkgs.gnugrep
          pkgs.gnupatch
          pkgs.gnused
          pkgs.jq
          pkgs.nix
          pkgs.nodejs_24
          pkgs.pnpm
        ];
        runtimeEnv = {
          PATCHED_CRATES = "${config.packages.patched-crates}";
          TURBOREPO_GITHUB = turbo.github;
          TURBOREPO_SRC = "${turbo.src}";
          TURBO_VERSION = turbo.version;
          pnpm_config_manage_package_manager_versions = "false";
        };
      };
    in
    {
      # Run after the turborepo input moves to a new tag and is updated.
      apps.bump-turbo.program = lib.getExe bumpTurbo;

      # Bumps the input to turbo's latest release; reports pr, issue or none.
      apps.follow-turbo.program = lib.getExe (
        config.scripts.executable {
          name = "follow-turbo";
          file = ./follow-turbo.sh;
          runtimeInputs = [
            pkgs.coreutils
            pkgs.gh
            pkgs.git
            pkgs.gnused
            pkgs.nix
            pkgs.nodejs_24
          ];
          runtimeEnv.CURRENT_VERSION = turbo.version;
        }
      );
    };
}
