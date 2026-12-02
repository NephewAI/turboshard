{ lib, ... }:
let
  steps = [
    "preBuild"
    "postInstall"
  ];
  wrapperOf = name: if lib.elem name steps then lib.mkBefore else lib.mkDefault;
in
{
  perSystem = _: {
    rust.crate2nixCrateAttributes =
      {
        attrs,
        crate,
        pkgs,
        ...
      }:
      let
        inherit (crate) name;
        nixpkgsOverrides = pkgs.defaultCrateOverrides;
        nixpkgsDefaultAttrs = lib.optionalAttrs (nixpkgsOverrides ? ${name}) (
          nixpkgsOverrides.${name} attrs
        );
      in
      lib.mkMerge [
        (lib.mapAttrs (_: lib.mkOptionDefault) attrs)
        (lib.mapAttrs wrapperOf nixpkgsDefaultAttrs)
      ];
  };
}
