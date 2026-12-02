{ lib, flake-parts-lib, ... }:
let
  inherit (lib) mkOption types;
in
{
  options.perSystem = flake-parts-lib.mkPerSystemOption (_: {
    options.rust.crate2nixCrateAttributes = mkOption {
      type = types.functionTo (
        types.submodule {
          freeformType = types.lazyAttrsOf types.raw;
          options = {
            preBuild = mkOption {
              type = types.lines;
              default = "";
              description = ''
                Shell steps run before the build. Lines from several modules
                join with newlines, and nixpkgs defaults come first.
              '';
            };
            postInstall = mkOption {
              type = types.lines;
              default = "";
              description = ''
                Shell steps run after the install. Lines from several modules
                join with newlines, and nixpkgs defaults come first.
              '';
            };
          };
        }
      );
      default = _: { };
      description = ''
        Attributes for one crate, as a function of
        `{ pkgs, attrs, crate, pin }`. Each override module adds its own
        attributes here, and crate2nix merges them into the crate's
        derivation. `crate.mode` is `test` when the build compiles the
        member's tests or doc tests, and `build` otherwise.
      '';
    };
  });
}
