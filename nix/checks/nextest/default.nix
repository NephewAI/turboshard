{
  config,
  lib,
  flake-parts-lib,
  ...
}:
let
  inherit (config) cargo;
  root = ../../..;
in
{
  options.perSystem = flake-parts-lib.mkPerSystemOption {
    options.rust.nextest = lib.mkOption {
      type = lib.types.raw;
      readOnly = true;
      description = ''
        The nextest helpers: `binaries`, which describes a member's crate2nix
        binaries to nextest, `env` for one member, `memberCheck`, which runs a
        script in a member's directory, and `staticTool` and `testInputs`.
      '';
    };
  };

  config.perSystem =
    { config, pkgs, ... }:
    let
      triple = pkgs.stdenv.hostPlatform.rust.rustcTarget;
      toolchain = config.rustToolchain;

      binaries = config.scripts.executable {
        name = "nextest-binaries";
        file = ./binaries.sh;
        runtimeInputs = [ pkgs.jq ];
        runtimeEnv.PROGRAM = "${./binaries.jq}";
      };

      # A static program for the recorder tests to run, under a name that
      # leaves the shell's own tools alone.
      staticTool = pkgs.runCommand "static-busybox" { } ''
        install -D ${pkgs.pkgsStatic.busybox}/bin/busybox $out/bin/static-busybox
      '';

      # The build inputs plus the tools the tests spawn; the recorder tests
      # build the preload shim with the C compiler.
      testInputs = [
        pkgs.curl
        pkgs.git
        pkgs.gzip
        pkgs.jq
        pkgs.nodejs_24
        pkgs.pnpm
        pkgs.stdenv.cc
        staticTool
      ];

      env =
        member:
        {
          MEMBER = member.name;
          CRATE = member.crateName;
          BINARIES = builtins.toJSON member.binaries;
          TRIPLE = triple;
          LIBDIR = "${toolchain}/lib/rustlib/${triple}/lib";
          RUST_BACKTRACE = "1";
          # Property tests draw the same inputs in every build.
          BOLERO_RANDOM_SEED = "1";
          # httpmock servers load native roots, and the sandbox has none.
          SSL_CERT_FILE = "${pkgs.cacert}/etc/ssl/certs/ca-bundle.crt";
          TURBOSHARD_ACTION_DIR = "${config.packages.expressions-helper}";
        }
        // cargo.env;

      # Runs a check script in one member's directory, with its metadata.
      memberCheck = lib.extendMkDerivation {
        constructDrv = pkgs.stdenv.mkDerivation;
        excludeDrvArgNames = [
          "member"
          "file"
          "runtimeInputs"
          "args"
        ];
        extendDrvArgs =
          _:
          {
            name,
            member,
            file,
            runtimeInputs ? [ ],
            args ? [ ],
            ...
          }:
          let
            check = config.scripts.executable {
              inherit name file runtimeInputs;
            };
            metadata = config.rust.workspaceMetadata;
          in
          {
            # crate2nix compiled the member at this same path in its sources.
            src = config.rust.testSourceOf member;
            nativeBuildInputs = [ check ];
            sourceRoot = "source";
            buildPhase = "${name} $out ${metadata} ${lib.escapeShellArgs args}";
            dontInstall = true;
          };
      };
    in
    {
      rust.nextest = {
        inherit
          binaries
          env
          memberCheck
          staticTool
          testInputs
          ;
      };

      rust.crateChecks.nextest.check =
        member:
        memberCheck {
          inherit member;
          name = "nextest-${member.name}";
          file = ./nextest.sh;
          runtimeInputs = [
            pkgs.cargo-nextest
            binaries
          ]
          ++ testInputs;
          args = [
            "${root + "/.config/nextest.toml"}"
            "${config.rust.buildTests { inherit (member) name; }}"
          ];
          env = env member;
        };
    };
}
