{ lib, ... }:
{
  perSystem = _: {
    # The static stdenv's -static breaks the build scripts, which run natively.
    rust.crate2nixCrateAttributes =
      { pkgs, ... }:
      lib.mkIf pkgs.stdenv.hostPlatform.isStatic {
        preConfigure = lib.concatStringsSep "; " [
          "NIX_CFLAGS_LINK_STATIC=$NIX_CFLAGS_LINK"
          "NIX_CFLAGS_LINK="
        ];
        postConfigure = "NIX_CFLAGS_LINK=$NIX_CFLAGS_LINK_STATIC";
      };
  };
}
