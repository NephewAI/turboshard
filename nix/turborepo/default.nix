{ config, lib, ... }:
let
  inherit (config) turbo;
in
{
  perSystem =
    { config, pkgs, ... }:
    let
      # The input's tree with the fork's patches applied.
      patched = pkgs.applyPatches {
        name = "turborepo-${turbo.version}-patched";
        inherit (turbo) src patches;
      };

      editTurbo = config.scripts.executable {
        name = "edit-turbo";
        file = ./edit-turbo.sh;
        runtimeInputs = [
          pkgs.coreutils
          pkgs.git
        ];
        runtimeEnv = {
          TURBO_VERSION = turbo.version;
          TURBOREPO_GITHUB = turbo.github;
        };
      };

      exportPatches = config.scripts.executable {
        name = "export-turbo-patches";
        file = ./export-turbo-patches.sh;
        runtimeInputs = [
          pkgs.coreutils
          pkgs.findutils
          pkgs.git
        ];
      };
    in
    {
      packages = {
        # The tree cut to what Cargo.toml and the parity tests read.
        patched-turborepo = config.scripts.run {
          name = "turborepo-${turbo.version}-crates";
          file = ./crates-only.sh;
          args = [ "${patched}" ];
        };
        edit-turbo = editTurbo;
        export-turbo-patches = exportPatches;
      };

      # nix run .#edit-turbo prints a throwaway patched checkout.
      apps.edit-turbo.program = lib.getExe editTurbo;

      # nix run .#export-turbo-patches <checkout> saves its commits as patches.
      apps.export-turbo-patches.program = lib.getExe exportPatches;
    };
}
