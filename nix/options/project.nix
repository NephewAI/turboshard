{ lib, ... }:
let
  inherit (lib) mkOption types;
in
{
  options.turboshard = {
    crateDependencies = mkOption {
      type = types.attrsOf (types.nullOr (types.listOf types.str));
      default = { };
      example.turboshard-plan = [
        "serde"
        "thiserror"
      ];
      description = ''
        The only crates a workspace crate may name as dependencies, dev
        dependencies and build dependencies. Every crate under crates/ needs an
        entry, and null leaves that crate unrestricted.
      '';
    };

    bannedCrates = mkOption {
      type = types.attrsOf (
        types.submodule {
          options.instead = mkOption {
            type = types.str;
            description = "What to use instead, shown when the ban fails.";
          };
        }
      );
      default = { };
      example.anyhow.instead = "a thiserror type, or eyre in commands";
      description = ''
        Crates no workspace crate may name directly. Other crates in the graph
        may still depend on them, so cargo-deny can't hold this ban.
      '';
    };

    armTarget = mkOption {
      type = types.str;
      default = "aarch64-unknown-linux-musl";
      description = "The Rust target of the cross compiled arm64 release.";
    };

    coverageIgnores = mkOption {
      type = types.listOf types.str;
      description = ''
        Globs for the files that the coverage gate leaves out: the tests,
        the shims and the examples.
      '';
    };

    docExampleLineLimit = mkOption {
      type = types.ints.positive;
      description = "Most non-blank lines in a doc example, hidden ones too.";
    };

    codeAnalysisLimits = mkOption {
      type = types.attrsOf types.ints.positive;
      description = "rust-code-analysis metric limits, enforced by treefmt.";
    };

    turborepo.github = mkOption {
      type = types.str;
      description = ''
        The GitHub repository, as owner/name, that the pinned turborepo tags
        come from. A stand-in for the NephewAI fork until the patches have a
        home there.
      '';
    };
  };
}
