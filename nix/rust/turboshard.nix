{
  lib,
  flake-parts-lib,
  ...
}:
let
  inherit (lib) mkOption types;
in
{
  options.perSystem = flake-parts-lib.mkPerSystemOption {
    options = {
      turboshardStatic = mkOption {
        type = types.package;
        readOnly = true;
        description = "The static release binary built for this system.";
      };
      turboshardCrossFor = mkOption {
        type = types.functionTo types.package;
        readOnly = true;
        description = ''
          A package set that targets arm64, to the static release binary cross
          compiled for it.
        '';
      };
      turboshardQuickStatic = mkOption {
        type = types.package;
        readOnly = true;
        description = ''
          The static binary built without fat LTO and with parallel code
          generation, for test builds of the action.
        '';
      };
      turboshardQuickCrossFor = mkOption {
        type = types.functionTo types.package;
        readOnly = true;
        description = ''
          A package set that targets arm64, to the quick static binary cross
          compiled for it.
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

      # Fat LTO and no symbols; every crate already aborts on panic.
      release = {
        extraRustcOpts = [
          "-C"
          "lto=fat"
          "-C"
          "strip=symbols"
        ];
      };

      # Test builds skip LTO and split code generation to link in minutes.
      quick = {
        extraRustcOpts = [
          "-C"
          "lto=off"
          "-C"
          "codegen-units=16"
          "-C"
          "strip=symbols"
        ];
      };

      buildWith =
        profile: p:
        let
          crate =
            (config.rust.buildMember {
              inherit p;
              name = "turboshard";
            }).override
              profile;
        in
        crate.overrideAttrs (
          old:
          {
            # The ghactions derive writes action.yml while this crate compiles.
            postInstall = lib.concatStringsSep "\n" [
              (old.postInstall or "")
              "install -D action/action.yml $out/share/action/action.yml"
            ];
            meta = {
              description = "Plan Turborepo tasks into GitHub Actions shards";
              homepage = "https://github.com/nephewai/turboshard";
              license = lib.licenses.mit;
              mainProgram = "turboshard";
            };
          }
          // lib.optionalAttrs p.stdenv.hostPlatform.isDarwin {
            # The fixup hooks sign the binary after this edits it.
            preFixup = lib.concatStringsSep "\n" [
              (old.preFixup or "")
              "bash ${./link-system-dylibs.sh} $out"
            ];
          }
        );
    in
    {
      turboshardStatic = buildWith release static;
      turboshardCrossFor = buildWith release;
      turboshardQuickStatic = buildWith quick static;
      turboshardQuickCrossFor = buildWith quick;

      packages = {
        default = config.turboshardStatic;
      }
      // lib.optionalAttrs hostPlatform.isLinux {
        turboshard-linux-arm64 = config.turboshardCrossFor arm;
      }
      // lib.optionalAttrs hostPlatform.isDarwin {
        turboshard-darwin-arm64 = config.turboshardStatic;
      };
    };
}
