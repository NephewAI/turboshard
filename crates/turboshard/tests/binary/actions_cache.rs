//! The binary as a shard reads its plan from the Actions cache, with no turbo
//! credentials in its environment.

use httpmock::{Method, MockServer};
use rstest::rstest;

use super::helpers::binary_runner::{
    build_variable, github_variables, run_binary,
};

/// A one-certificate root store, standing in for the runner's.
const CA_BUNDLE: &str =
    concat!(env!("CARGO_MANIFEST_DIR"), "/tests/binary/ca-bundle.pem");

/// The runtime token that the step carries.
const TOKEN: &str = "runtime-token";

/// The shard that the plan job routed to the Actions cache.
const SHARD: &str = r#"{"name":"n","group":"g","index":1,"pool":"p",
    "runs-on":"x","needs":{},"has":{},"plan":{"attempt":1,
    "step":{"job":"plan","action":"__run"},"store":"actions"}}"#;

/// The plan that the plan job stored, with the shard's entry.
const PLAN: &str = r#"{"shards":[{"name":"n","group":"g","index":1,
    "pool":"p","runs-on":"x","cpus":2,"ram":8,"concurrency":2,"workers":1,
    "seconds":1,"needs":{},"has":{},"sparse":"/packages/","tasks":[]}],
    "hashes":{},"tasks":[]}"#;

#[rstest]
#[case::run("run", "")]
#[case::checkout_set("checkout-set", "/packages/")]
fn a_shard_reads_its_plan_from_the_actions_cache_without_turbo_credentials(
    #[case] command: &str,
    #[case] sparse: &str,
) {
    let server = MockServer::start();
    let lookup = server.mock(|when, then| {
        when.method(Method::GET)
            .path("/case/_apis/artifactcache/cache")
            .header("authorization", format!("Bearer {TOKEN}"));
        then.status(200).json_body(serde_json::json!({
            "archiveLocation": server.url("/case/archive"),
        }));
    });
    let archive = server.mock(|when, then| {
        when.method(Method::GET).path("/case/archive");
        then.status(200).body(PLAN);
    });
    let directory = tempfile::tempdir().unwrap();
    let mut vars = github_variables(directory.path());
    vars.extend([
        build_variable("GITHUB_API_URL", server.base_url()),
        build_variable("ACTIONS_CACHE_URL", server.url("/case")),
        build_variable("ACTIONS_RUNTIME_TOKEN", TOKEN),
        build_variable("INPUT_COMMAND", command),
        build_variable("INPUT_SHARD", SHARD),
        // The client needs a root store; a runner has one, a sandbox doesn't.
        build_variable("SSL_CERT_FILE", CA_BUNDLE),
    ]);
    let output = run_binary(&vars).unwrap();
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!stderr.contains("panicked"), "{stderr}");
    assert_eq!(lookup.calls(), 1, "{stderr}");
    assert_eq!(archive.calls(), 1, "{stderr}");
    if !sparse.is_empty() {
        let outputs =
            std::fs::read_to_string(directory.path().join("output")).unwrap();
        assert!(outputs.contains(sparse), "{outputs}");
        assert_eq!(output.status.code(), Some(0), "{stderr}");
    }
}
