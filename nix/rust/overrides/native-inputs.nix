{ lib, ... }:
{
  perSystem = _: {
    # Tools that build scripts run on the build platform.
    rust.crate2nixCrateAttributes =
      { crate, pkgs, ... }:
      let
        tools = pkgs.buildPackages;
        needs = {
          turborepo-hash = [ tools.capnproto ];
          turborepo-lockfile-hash = [ tools.capnproto ];
          turborepo-daemon = [ tools.protobuf ];
          aws-lc-sys = [ tools.cmake ];
        };
      in
      lib.mkMerge [
        (lib.mkIf (needs ? ${crate.name}) {
          nativeBuildInputs = needs.${crate.name};
        })
        # nixpkgs links a system aws-lc, which this build does not find.
        (lib.mkIf (crate.name == "aws-lc-sys") {
          env.AWS_LC_SYS_USE_SYSTEM = "0";
          buildInputs = [ ];
        })
        (lib.mkIf (crate.name == "turborepo-daemon") {
          PROTOC = lib.getExe tools.protobuf;
        })
        # nixpkgs links Nix's libzstd, a dylib on macOS that the release
        # binary must not depend on, so macOS builds zstd's bundled source.
        (lib.mkIf (crate.name == "zstd-sys" && pkgs.stdenv.hostPlatform.isDarwin) {
          ZSTD_SYS_USE_PKG_CONFIG = null;
          nativeBuildInputs = [ ];
          buildInputs = [ ];
        })
      ];
  };
}
