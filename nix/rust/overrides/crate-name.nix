{ lib, ... }:
{
  perSystem = _: {
    rust.crate2nixCrateAttributes =
      { attrs, crate, ... }:
      let
        crateName = attrs.libName or crate.name;
      in
      {
        CARGO_CRATE_NAME = lib.replaceStrings [ "-" ] [ "_" ] crateName;
      };
  };
}
