{ config, lib, ... }:
let
  inherit (config.turboshard) coverageIgnores;
  newest = lib.last config.turboPins;
  root = ../../..;
  # A crate with no library is a main.rs shim, which the gate skips.
  isGated = m: m.hasLibrary && lib.hasPrefix "crates/" m.directory;
in
{
  perSystem =
    { config, pkgs, ... }:
    let
      triple = pkgs.stdenv.hostPlatform.rust.rustcTarget;
      toolchain = config.rustToolchainFor newest;
      llvmBin = "${toolchain}/lib/rustlib/${triple}/bin";
      instrument = {
        extraRustcOpts = [
          "-C"
          "instrument-coverage"
        ];
      };

      # Where profiles go; the tests bake it in for the binary they spawn.
      profileDir = "/build/source/profiles";

      # Only the member is instrumented; dependencies stay the cached builds.
      instrumented =
        m:
        ((config.rust.buildTests { inherit (m) name; }).override instrument)
        .overrideAttrs
          {
            LLVM_PROFILE_FILE = "${profileDir}/%p-%m.profraw";
          };

      doctestWrapper =
        name:
        config.scripts.executable {
          inherit name;
          file = ./${name}.sh;
          runtimeInputs = [ toolchain ];
        };

      coverageExport = config.scripts.executable {
        name = "coverage-export";
        file = ./export.sh;
        runtimeInputs = [
          pkgs.grcov
          pkgs.gnused
        ];
      };

      doctests =
        member:
        let
          builder = "${doctestWrapper "doctest-builder"}/bin/doctest-builder";
          runner = "${doctestWrapper "doctest-runner"}/bin/doctest-runner";
        in
        (
          (config.rust.buildMember {
            inherit (member) name;
            mode = "test";
          }).override
            instrument
        ).overrideAttrs
          {
            postBuild =
              "source ${../../rust/rustdoc-hook.sh} --test -Z unstable-options"
              + " --merge-doctests=no"
              + " --test-builder ${builder} --test-runtool ${runner}"
              + " --persist-doctests $lib/doctests";
          };

      gate = lib.extendMkDerivation {
        constructDrv = config.rust.nextest.memberCheck;
        extendDrvArgs =
          _:
          { member, ... }:
          {
            name = "coverage-${member.name}";
            file = ./coverage.sh;
            runtimeInputs = [
              pkgs.cargo-nextest
              pkgs.gawk
              config.rust.nextest.binaries
              coverageExport
            ]
            ++ config.rust.nextest.testInputs;
            args = [
              "${instrumented member}"
              "${(doctests member).lib}"
              "${root + "/.config/nextest.toml"}"
            ];
            env = config.rust.nextest.env member // {
              IGNORE = toString coverageIgnores;
              # buildRustCrate remaps each crate's root to /<name>-<version>.
              SOURCE_ROOT = "/${member.name}-${member.package.version}";
              DIRECTORY = member.directory;
              LLVM_BIN = llvmBin;
              PROFILE_DIR = profileDir;
            };
          };
      };
    in
    {
      # Each crate's own tests and doc tests run every line it holds.
      rust.crateChecks.coverage = {
        appliesTo = isGated;
        check = member: gate { inherit member; };
      };
    };
}
