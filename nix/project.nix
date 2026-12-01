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

    crateDependencies.turboshard = [
      "actions-rs"
      "assert_cmd"
      "bolero"
      "bolero-generator"
      "bytes"
      "chrono"
      "color-eyre"
      "envy"
      "eyre"
      "futures"
      "ghactions"
      "github-actions-models"
      "http"
      "http-body-util"
      "httpmock"
      "indexmap"
      "mimalloc"
      "nix"
      "octocrab"
      "percent-encoding"
      "schemars"
      "serde"
      "serde_json"
      "serde_yaml_ng"
      "tempfile"
      "thiserror"
      "tokio"
      "tracing"
      "tracing-error"
      "tracing-subscriber"
      "turboshard-config"
      "turboshard-plan"
      "turboshard-setups"
      "turboshard-turbo"
      "url"
    ];

    crateDependencies.turboshard-setups = [
      "actions-rs"
      "bolero"
      "bolero-generator"
      "bytes"
      "futures"
      "github-actions-expressions"
      "github-actions-models"
      "percent-encoding"
      "serde"
      "serde_json"
      "serde_yaml_ng"
      "sha2"
      "tempfile"
      "thiserror"
      "tokio"
      "tokio-util"
      "turboshard-config"
      "turboshard-plan"
      "zip"
    ];

    crateDependencies.turboshard-turbo = [
      "bolero"
      "bolero-generator"
      "futures"
      "httpmock"
      "indexmap"
      "semver"
      "serde"
      "serde_json"
      "sha2"
      "tempfile"
      "thiserror"
      "tokio"
      "tracing"
      "turbopath"
      "turborepo-api-client"
      "turborepo-cache"
      "turborepo-config"
      "turborepo-engine"
      "turborepo-lockfiles"
      "turborepo-log"
      "turborepo-query-api"
      "turborepo-repository"
      "turborepo-run"
      "turborepo-run-opts"
      "turborepo-signals"
      "turborepo-task-id"
      "turborepo-telemetry"
      "turborepo-types"
      "turborepo-ui"
      "turborepo-vercel-api-mock"
      "turboshard-plan"
      "turboshard-turbo"
    ];

    crateDependencies.turboshard-config = [
      "bolero"
      "bolero-generator"
      "indexmap"
      "insta"
      "jsonschema"
      "saphyr-parser"
      "schemars"
      "serde"
      "serde_json"
      "serde_path_to_error"
      "serde_yaml_ng"
      "strsim"
      "thiserror"
      "tokio"
      "turboshard-plan"
    ];

    # The binary names the GitHub stack freely.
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
