{
  config,
  lib,
  flake-parts-lib,
  ...
}:
let
  inherit (lib) mkOption types;
  inherit (config.turboshard) turborepo;
  newest = lib.last config.turboPins;
in
{
  options.perSystem = flake-parts-lib.mkPerSystemOption {
    options.turborepoFor = mkOption {
      type = types.functionTo types.package;
      readOnly = true;
      description = ''
        A turbo pin's tag with the fork's patches applied, cut down to the
        files that Cargo.toml's path dependencies and the parity tests read.
      '';
    };
  };

  config.perSystem =
    { config, pkgs, ... }:
    let
      github = lib.splitString "/" turborepo.github;

      tag =
        pin:
        pkgs.fetchFromGitHub {
          owner = lib.head github;
          repo = lib.last github;
          rev = "v${pin.version}";
          hash = pin.sourceHash;
        };

      patched =
        pin:
        if pin.patches == [ ] then
          tag pin
        else
          pkgs.applyPatches {
            name = "turborepo-${pin.version}-patched";
            src = tag pin;
            inherit (pin) patches;
          };

      editTurbo = config.scripts.executable {
        name = "edit-turbo";
        file = ./edit-turbo.sh;
        runtimeInputs = [
          pkgs.coreutils
          pkgs.git
        ];
        runtimeEnv = {
          NEWEST_PIN = newest.version;
          TURBOREPO_GITHUB = turborepo.github;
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
      turborepoFor =
        pin:
        config.scripts.run {
          name = "turborepo-${pin.version}-crates";
          file = ./crates-only.sh;
          args = [ "${patched pin}" ];
        };

      packages = {
        # What Cargo.toml reads for turbo: the newest pin.
        patched-turborepo = config.turborepoFor newest;
        edit-turbo = editTurbo;
        export-turbo-patches = exportPatches;
      };

      # nix run .#edit-turbo [version] prints a throwaway patched checkout.
      apps.edit-turbo.program = lib.getExe editTurbo;

      # nix run .#export-turbo-patches <checkout> saves its commits as patches.
      apps.export-turbo-patches.program = lib.getExe exportPatches;
    };
}
