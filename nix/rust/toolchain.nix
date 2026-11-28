{
  config,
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
      staticTarget = mkOption {
        type = types.str;
        readOnly = true;
        description = "The Rust target of the static build for this system.";
      };
      craneLibFor = mkOption {
        type = types.functionTo types.raw;
        readOnly = true;
        description = "crane on the nightly that a turbo pin names.";
      };
    };
  };

  config.perSystem =
    { pkgs, ... }:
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
            "rustc-codegen-cranelift-preview"
            "rust-src"
            "rustfmt"
          ];
          # The static host target, and arm64 for the cross build.
          targets = lib.optionals packages.stdenv.hostPlatform.isLinux (
            lib.unique [
              static
              config.turboshard.armTarget
            ]
          );
        };
    in
    {
      staticTarget = pkgs.pkgsStatic.stdenv.hostPlatform.rust.rustcTarget;
      rustToolchainFor = toolchainOn pkgs;
      craneLibFor =
        pin:
        (inputs.crane.mkLib pkgs).overrideToolchain (
          packages: toolchainOn packages pin
        );
    };
}
