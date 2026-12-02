{
  config,
  lib,
  flake-parts-lib,
  ...
}:
let
  inherit (lib) mkOption types;
  inherit (config) turboPins;
  newest = lib.last turboPins;
  attrName =
    version: "turboshard-turbo-${lib.replaceStrings [ "." ] [ "_" ] version}";
in
{
  options.perSystem = flake-parts-lib.mkPerSystemOption {
    options = {
      turboshardFor = mkOption {
        type = types.functionTo types.package;
        readOnly = true;
        description = "The static release binary built against one turbo pin.";
      };
      turboshardCrossFor = mkOption {
        type = types.functionTo (types.functionTo types.package);
        readOnly = true;
        description = ''
          A package set that targets arm64, then a turbo pin, to the static
          release binary cross compiled for it.
        '';
      };
    };
  };

  config.perSystem =
    { config, pkgs, ... }:
    let
      inherit (pkgs.stdenv) hostPlatform;
      static = if hostPlatform.isLinux then pkgs.pkgsStatic else pkgs;
      arm = pkgs.pkgsCross.aarch64-multiplatform-musl.pkgsStatic;

      # Fat LTO, abort on panic and no symbols, as the release profile says.
      releaseOptions = [
        "-C"
        "lto=fat"
        "-C"
        "panic=abort"
        "-C"
        "strip=symbols"
      ];

      buildFor =
        pin: p:
        let
          crate =
            (config.rust.buildMember {
              inherit pin p;
              name = "turboshard";
            }).override
              {
                extraRustcOpts = releaseOptions;
              };
        in
        crate.overrideAttrs (old: {
          # The ghactions derive writes action.yml while this crate compiles.
          postInstall = lib.concatStringsSep "\n" [
            (old.postInstall or "")
            "install -D action/action.yml $out/share/action/action.yml"
          ];
          passthru = (old.passthru or { }) // {
            inherit pin;
          };
          meta = {
            description = "Plan Turborepo tasks into GitHub Actions shards";
            homepage = "https://github.com/nephewai/turboshard";
            license = lib.licenses.mit;
            mainProgram = "turboshard";
          };
        });

      built = lib.listToAttrs (
        map (pin: {
          name = attrName pin.version;
          value = config.turboshardFor pin;
        }) turboPins
      );
    in
    {
      turboshardFor = pin: buildFor pin static;
      turboshardCrossFor = p: pin: buildFor pin p;

      packages =
        built
        // {
          default = built.${attrName newest.version};
        }
        // lib.optionalAttrs hostPlatform.isLinux {
          turboshard-linux-arm64 = config.turboshardCrossFor arm newest;
        };
    };
}
