{ lib, ... }:
let
  source = lib.fileset.toSource {
    root = ../../../crates/turboshard-turbo/shim;
    fileset = ../../../crates/turboshard-turbo/shim;
  };
in
{
  perSystem =
    { config, pkgs, ... }:
    let
      # A plain C library for glibc, which Ubuntu runners and Nix's Node load.
      buildShim =
        p:
        let
          prefix = p.stdenv.cc.targetPrefix;
        in
        config.scripts.run {
          name = "trace-shim";
          file = ./build.sh;
          runtimeInputs = [
            p.stdenv.cc
            p.stdenv.cc.bintools
            pkgs.coreutils
            pkgs.gnugrep
            pkgs.patchelf
          ];
          env = {
            CC = "${prefix}cc";
            STRIP = "${prefix}strip";
            OBJDUMP = "${prefix}objdump";
            READELF = "${prefix}readelf";
          };
          args = [ "${source}" ];
        };

      shims = {
        x86_64-linux = {
          linux-x64 = buildShim pkgs;
          linux-arm64 = buildShim pkgs.pkgsCross.aarch64-multiplatform;
        };
      };
    in
    {
      # One folder for each Linux architecture that the host builds.
      packages.trace-shims = pkgs.linkFarm "trace-shims" (
        lib.mapAttrsToList (name: shim: {
          inherit name;
          path = "${shim}/lib";
        }) (shims.${pkgs.stdenv.hostPlatform.system} or { })
      );
    };
}
