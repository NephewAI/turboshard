# nix/rust/turbo-pins.nix
{ lib, ... }:
let
  inherit (lib) mkOption types;
  pins = ../../pins;

  readPin = version: {
    inherit version;
    lock = pins + "/${version}/Cargo.lock";
    toolchain = pins + "/${version}/rust-toolchain.toml";
  };
in
{
  options.turboPins = mkOption {
    type = types.listOf types.raw;
    description = "Every supported turbo, oldest first, with its lockfile and toolchain.";
  };

  config.turboPins = lib.pipe pins [
    builtins.readDir
    (lib.filterAttrs (_: kind: kind == "directory"))
    builtins.attrNames
    (lib.sort (a: b: builtins.compareVersions a b < 0))
    (map readPin)
  ];
}
