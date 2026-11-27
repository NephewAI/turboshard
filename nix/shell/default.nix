{ config, lib, ... }:
let
  newest = lib.last config.turboPins;
in
{
  perSystem =
    { config, pkgs, ... }:
    let
      toolchain = config.rustToolchainFor newest;
      linkPatched = config.scripts.executable {
        name = "link-patched";
        file = ./link-patched.sh;
        runtimeInputs = [
          pkgs.coreutils
          pkgs.git
          pkgs.nix
        ];
      };
      hook = config.scripts.executable {
        name = "dev-shell-hook";
        file = ./hook.sh;
        runtimeInputs = [
          linkPatched
          config.packages.vendor-turbo
          pkgs.git
        ];
        runtimeEnv.PATCHED_CRATES = "${config.packages.patched-crates}";
      };
    in
    {
      packages.link-patched = linkPatched;

      devShells.default = pkgs.mkShell {
        packages = [
          toolchain
          config.treefmt.build.wrapper
          config.packages.export-turbo-patches
          config.packages.vendor-turbo
          config.vale.package
          pkgs.actionlint
          pkgs.ast-grep
          pkgs.capnproto
          pkgs.cargo-deny
          pkgs.cargo-llvm-cov
          pkgs.cargo-nextest
          pkgs.cmake
          pkgs.editorconfig-checker
          pkgs.git
          pkgs.gum
          pkgs.jq
          pkgs.nodejs_24
          pkgs.pkg-config
          pkgs.pkl
          pkgs.pnpm
          pkgs.protobuf
          pkgs.rust-code-analysis
          pkgs.shellcheck
          pkgs.shfmt
        ];
        shellHook = lib.getExe hook;
        env.RUST_SRC_PATH = "${toolchain}/lib/rustlib/src/rust/library";
      };
    };
}
