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
          pkgs.git
          pkgs.coreutils
        ];
      };
    in
    {
      devShells.default = pkgs.mkShell {
        packages = [
          toolchain
          pkgs.cargo-nextest
          pkgs.cargo-llvm-cov
          pkgs.cargo-deny
          pkgs.capnproto
          pkgs.cmake
          pkgs.pkg-config
          pkgs.protobuf
          pkgs.ast-grep
          pkgs.gum
          pkgs.jq
          pkgs.git
          pkgs.nodejs_24
          pkgs.pnpm
          pkgs.pkl
          pkgs.vale
          pkgs.actionlint
          pkgs.shellcheck
          pkgs.shfmt
        ];
        shellHook = "${lib.getExe linkPatched} ${config.packages.patched-bolero}";
        env.RUST_SRC_PATH = "${toolchain}/lib/rustlib/src/rust/library";
      };
    };
}
