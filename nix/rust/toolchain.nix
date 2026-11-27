{
  inputs,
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
      rustToolchainFor = mkOption {
        type = types.functionTo types.package;
        readOnly = true;
        description = "The nightly a turbo pin's rust-toolchain.toml names.";
      };
      craneLibFor = mkOption {
        type = types.functionTo types.raw;
        readOnly = true;
        description = "crane on the nightly that a turbo pin names.";
      };
    };
  };

  config.perSystem =
    { config, pkgs, ... }:
    let
      toolchainOn =
        packages: pin:
        let
          rustBin = inputs.rust-overlay.lib.mkRustBin { } packages;
          static = packages.pkgsStatic.stdenv.hostPlatform.rust.rustcTarget;
        in
        # override replaces the file's components, so this names them all.
        (rustBin.fromRustupToolchainFile pin.toolchain).override {
          extensions = [
            "clippy"
            "llvm-tools-preview"
            "rust-src"
            "rustfmt"
          ];
          targets = lib.optional packages.stdenv.hostPlatform.isLinux static;
        };
    in
    {
      rustToolchainFor = toolchainOn pkgs;
      craneLibFor =
        pin: (inputs.crane.mkLib pkgs).overrideToolchain (packages: toolchainOn packages pin);
    };
}
