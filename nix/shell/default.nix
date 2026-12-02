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
          pkgs.git
        ];
        runtimeEnv.PATCHED_CRATES = "${config.packages.patched-crates}";
        runtimeEnv.EXPRESSION_HELPER = "${config.packages.expressions-helper}";
      };
      # Dev shell builds link with wild, as nextphew's do.
      wildHook = pkgs.makeSetupHook {
        name = "wild-hook";
        propagatedBuildInputs = [ pkgs.wild ];
      } ./wild-hook.sh;
    in
    {
      packages.link-patched = linkPatched;

      devShells.default = pkgs.mkShell {
        packages = [
          toolchain
          config.treefmt.build.wrapper
          config.packages.edit-turbo
          config.packages.regenerate-cargo-nix
          config.packages.export-turbo-patches
          config.vale.package
          pkgs.actionlint
          pkgs.ast-grep
          pkgs.capnproto
          pkgs.cargo-deny
          pkgs.cargo-llvm-cov
          pkgs.cargo-mutants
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
        ]
        ++ lib.optionals pkgs.stdenv.hostPlatform.isLinux [ wildHook ]
        ++ [
          hook
          pkgs.kache
        ];
        shellHook = builtins.readFile ./shell-env.sh;
        env = {
          RUST_SRC_PATH = "${toolchain}/lib/rustlib/src/rust/library";
          RUSTC_WRAPPER = "kache";
        };
      };
    };
}
