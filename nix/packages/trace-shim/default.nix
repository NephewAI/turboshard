{ lib, ... }:
let
  source = lib.fileset.toSource {
    root = ../../../crates/turboshard-turbo/shim;
    fileset = ../../../crates/turboshard-turbo/shim;
  };

  # The shim is a plain C library for glibc, so Ubuntu runners and Nix's Node
  # load it; its symbols stay at glibc 2.34 or older, which check.sh enforces.
  buildShim =
    p:
    p.stdenv.mkDerivation {
      name = "trace-shim";
      src = source;
      hardeningDisable = [ "fortify" ];
      nativeBuildInputs = [ p.buildPackages.patchelf ];
      dontFixup = true;
      buildPhase = ''
        runHook preBuild
        $CC -shared -fPIC -O2 -Wall -Wextra -Wno-unused-parameter \
          -o trace-shim.so trace_shim.c
        patchelf --remove-rpath trace-shim.so
        $STRIP --strip-unneeded trace-shim.so
        runHook postBuild
      '';
      installPhase = ''
        runHook preInstall
        install -D trace-shim.so $out/lib/trace-shim.so
        runHook postInstall
      '';
      doInstallCheck = true;
      installCheckPhase = ''
        bash ${./check.sh} $out/lib/trace-shim.so
      '';
    };
in
{
  perSystem =
    { pkgs, ... }:
    let
      shims = {
        x86_64-linux = {
          linux-x64 = buildShim pkgs;
          linux-arm64 = buildShim pkgs.pkgsCross.aarch64-multiplatform;
        };
      };
    in
    {
      # The shim of each Linux architecture that the host builds, in a folder
      # named like the action's own.
      packages.trace-shims = pkgs.linkFarm "trace-shims" (
        lib.mapAttrsToList (name: shim: {
          inherit name;
          path = "${shim}/lib";
        }) (shims.${pkgs.stdenv.hostPlatform.system} or { })
      );
    };
}
