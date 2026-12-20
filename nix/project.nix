_: {
  turboshard = {
    # No direct tokio, reqwest or turbo run; task-id still brings tokio in.
    crateDependencies.turboshard-plan = [
      "ascent"
      "ascent-byods-rels"
      "bolero"
      "bolero-generator"
      "indexmap"
      "itertools"
      "schemars"
      "serde"
      "serde_json"
      "serde_with"
      "thiserror"
      "turborepo-task-id"
    ];

    crateDependencies.turboshard = [
      "actions-rs"
      "askama"
      "assert_cmd"
      "bolero"
      "bolero-generator"
      "camino"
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
      "insta"
      "itertools"
      "jiff"
      "miette"
      "mimalloc"
      "nix"
      "octocrab"
      "opendal-core"
      "opendal-http-transport-reqwest"
      "opendal-service-ghac"
      "percent-encoding"
      "rstest"
      "rustls"
      "secrecy"
      "serde"
      "serde-saphyr"
      "serde_json"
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
      "encoding_rs"
      "futures"
      "github-actions-expressions"
      "github-actions-models"
      "insta"
      "nix"
      "percent-encoding"
      "rstest"
      "secrecy"
      "serde"
      "serde-saphyr"
      "serde_json"
      "sha2"
      "tempfile"
      "thiserror"
      "tokio"
      "tokio-util"
      "turboshard-config"
      "turboshard-plan"
      "uuid"
      "zip"
    ];

    crateDependencies.turboshard-turbo = [
      "bolero"
      "bolero-generator"
      "derive_more"
      "futures"
      "gix-hash"
      "httpmock"
      "insta"
      "itertools"
      "miette"
      "nix"
      "quick-xml"
      "rstest"
      "serde"
      "serde-saphyr"
      "serde_json"
      "sha2"
      "tempfile"
      "thiserror"
      "tokio"
      "tracing"
      "tracing-subscriber"
      "turbopath"
      "turborepo-api-client"
      "turborepo-cache"
      "turborepo-config"
      "turborepo-engine"
      "turborepo-lockfiles"
      "turborepo-log"
      "turborepo-process"
      "turborepo-query-api"
      "turborepo-repository"
      "turborepo-run"
      "turborepo-run-opts"
      "turborepo-signals"
      "turborepo-task-id"
      "turborepo-telemetry"
      "turborepo-turbo-json"
      "turborepo-types"
      "turborepo-ui"
      "turborepo-vercel-api-mock"
      "turboshard-plan"
      "turboshard-turbo"
    ];

    crateDependencies.turboshard-config = [
      "bolero"
      "bolero-generator"
      "gix-hash"
      "indexmap"
      "insta"
      "itertools"
      "jsonschema"
      "miette"
      "schemars"
      "serde"
      "serde-saphyr"
      "serde_json"
      "serde_path_to_error"
      "serde_with"
      "strsim"
      "thiserror"
      "tokio"
      "turboshard-plan"
    ];

    # bolero and turbo's crates depend on anyhow, so cargo-deny can't ban it.
    bannedCrates = {
      anyhow.instead = "a thiserror type in libraries, eyre in commands";
      async-trait.instead = "async fn in traits";
    };

    # The tests, their support and the integration tests are not measured.
    coverageIgnores = [
      "**/*_tests.rs"
      "**/*_tests/**"
      "**/tests/**"
      "**/main.rs"
      "**/examples/**"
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

  };
}
