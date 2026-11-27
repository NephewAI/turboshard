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
    options = {
      turborepoFor = mkOption {
        type = types.functionTo types.package;
        readOnly = true;
        description = ''
          A turbo pin's tag with the fork's patches applied, cut down to the
          vendor/turborepo tree that Cargo.toml's path dependencies read.
        '';
      };
      turborepoFullFor = mkOption {
        type = types.functionTo types.package;
        readOnly = true;
        description = "A turbo pin's whole patched checkout, for diffing.";
      };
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

      vendorTurbo = config.scripts.executable {
        name = "vendor-turbo";
        file = ./vendor-turbo.sh;
        runtimeInputs = [
          pkgs.coreutils
          pkgs.git
        ];
        runtimeEnv = {
          NEWEST_PIN = newest.version;
          TURBOREPO_GITHUB = turborepo.github;
        };
      };
    in
    {
      turborepoFullFor = patched;

      turborepoFor =
        pin:
        config.scripts.run {
          name = "turborepo-${pin.version}-crates";
          file = ./crates-only.sh;
          args = [ "${patched pin}" ];
        };

      packages.vendor-turbo = vendorTurbo;

      # nix run .#vendor-turbo [version] puts the patched tag in vendor/.
      apps.vendor-turbo.program = lib.getExe vendorTurbo;
    };
}
