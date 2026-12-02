{
  config,
  inputs,
  lib,
  ...
}:
let
  newest = lib.last config.turboPins;
in
{
  imports = [ inputs.treefmt-nix.flakeModule ];

  perSystem =
    { config, ... }:
    {
      checks.treefmt = config.treefmt.build.check inputs.self;

      treefmt = {
        projectRootFile = ".editorconfig";
        flakeCheck = false;

        settings.global.excludes = [
          # Copied from turbo and recorded from GitHub; they keep their bytes.
          "tests/fixtures/**"
          "crates/turboshard/src/actions/api/fixtures/**"
          "crates/turboshard-setups/src/expr/fixtures/**"
          "**/*.lock"
          "**/pnpm-lock.yaml"
          "**/package-lock.json"
          "*.envrc"
          # Patches apply byte for byte.
          "patches/**"
          # The pins' files come from turbo.
          "pins/*/rust-toolchain.toml"
          "pins/*/Cargo.lock"
          "pins/*/turborepo.hash"
          "rule-tests/__snapshots__/**"
        ];

        programs = {
          deadnix.enable = true;
          nixf-diagnose = {
            enable = true;
            # Lint only; the fixes are left for a person to review.
            autoFix = false;
          };
          nixfmt = {
            enable = true;
            width = 80;
          };
          oxfmt.enable = true;
          shellcheck.enable = true;
          shfmt = {
            enable = true;
            indent_size = 2;
          };
          rustfmt = {
            enable = true;
            package = config.rustToolchainFor newest;
          };
          statix.enable = true;
          toml-sort.enable = true;
        };
      };
    };
}
