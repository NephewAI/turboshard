//! Warm-up requests against the shared mock server.

use std::path::Path;

use httpmock::Method;
use rstest::rstest;

use super::helpers::MOCK_SERVER;
use crate::cache::CacheConnections;
use crate::graph::{GraphWalk, LoadOptions};
use crate::lib_tests::helpers::open_case_number;
use crate::settings::TurboSettings;

#[rstest]
#[case::with_credentials(true, true, 32)]
#[case::without_credentials(true, false, 0)]
#[case::no_connections(false, true, 0)]
#[tokio::test(flavor = "multi_thread")]
async fn warming_opens_32_connections_only_for_a_linked_cache(
    #[case] opened: bool,
    #[case] linked: bool,
    #[case] requests: usize,
) {
    let prefix = format!("/warm-{}", open_case_number());
    let mock = MOCK_SERVER
        .mock_async(|when, then| {
            when.method(Method::HEAD)
                .path(format!("{prefix}/v8/artifacts/status"));
            then.status(401);
        })
        .await;
    let api = ("TURBO_API", format!("{}{prefix}", MOCK_SERVER.base_url()));
    let team = ("TURBO_TEAMID", "team_warm_case".to_owned());
    let token = ("TURBO_TOKEN", "run-token".to_owned());
    let vars = [Some(api), linked.then_some(team), linked.then_some(token)];
    let settings: TurboSettings = vars
        .into_iter()
        .flatten()
        .map(|(name, value)| (String::from(name), value))
        .collect();
    let dir = tempfile::tempdir().expect("a temporary directory");
    let connections = CacheConnections::open_connections(&settings, dir.path())
        .expect("connections open");
    let options = LoadOptions {
        tasks: Vec::new(),
        walk: GraphWalk::Shared,
        affected_base: None,
        settings,
        staging: dir.path().to_path_buf(),
        connections: opened.then_some(connections),
    };
    options.warm_cache_connections().await;
    mock.assert_calls_async(requests).await;
}

#[test]
fn a_relative_staging_path_fails_to_open() {
    let settings = TurboSettings::default();
    let opened =
        CacheConnections::open_connections(&settings, Path::new("relative"));
    assert!(opened.is_err());
}
