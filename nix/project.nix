{ lib, ... }:
{
  turboshard = {
    # No direct tokio, reqwest or turbo run; task-id still brings tokio in.
    crateDependencies.turboshard-plan = [
      "ascent"
      "ascent-byods-rels"
      "bolero"
      "bolero-generator"
      "indexmap"
      "schemars"
      "serde"
      "serde_json"
      "thiserror"
      "turborepo-task-id"
    ];

    # The binary and library crate names turbo and the GitHub stack freely.
    crateDependencies.turboshard = null;
    crateDependencies.turboshard-e2e-cache = null;

    # bolero and turbo's crates depend on anyhow, so cargo-deny can't ban it.
    bannedCrates = {
      anyhow.instead = "a thiserror type in libraries, eyre in commands";
      async-trait.instead = "async fn in traits";
    };

    # The tests and their support, which lives under tests/, are not measured.
    coverageIgnores = lib.concatStringsSep "|" [
      "/tests\\.rs"
      "/tests/"
      "/main\\.rs"
      "/examples/"
    ];

    docExampleLineLimit = 15;

    # Mirrors wemake-python-styleguide's defaults.
    codeAnalysisLimits = {
      cognitive = 12;
      averageCognitive = 8;
      cyclomatic = 10;
      arguments = 5;
      exits = 5;
      methods = 7;
      functionsPerFile = 7;
      linesPerFile = 120;
    };

    turborepo.github = "vercel/turborepo";
  };
}
