{ lib, ... }:
{
  turboshard = {
    # The planner stays pure: no tokio, reqwest or turbo's run.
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

    # bolero and turbo's crates depend on anyhow, so cargo-deny can't ban it.
    bannedCrates = {
      anyhow.instead = "a thiserror type in libraries, eyre in commands";
      async-trait.instead = "async fn in traits";
    };

    # Each crate's own tests run every line it holds, not the tests themselves.
    coverageIgnores = lib.concatStringsSep "|" [
      "/tests\\.rs"
      "/tests/"
      "/support\\.rs"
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
