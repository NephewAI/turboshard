//! Probes against a mock: each fleet's token, its failure and its deadline.

use std::time::Duration;

use httpmock::Method;
use rstest::rstest;
use secrecy::SecretString;
use turboshard_plan::ProbeResult;

use super::{FleetSource, RunnerFleet};
use crate::github::github_tests::PATIENT;
use crate::lib_tests::helpers::mock_github::{
    self, MockGithub, list_labels, make_list_answer, make_runner_example,
};

/// The path of the repository's runner listing, below the repository's path.
const REPO_RUNNERS: &str = "/actions/runners";

/// The path of an organization's runner group listing, below the
/// organization's path.
const GROUPS: &str = "/actions/runner-groups";

/// The path of the runner listing of the example's first group, below the
/// organization's path.
const GROUP_RUNNERS: &str = "/actions/runner-groups/1/runners";

/// A deadline that a stalled probe outruns.
const SHORT: Duration = Duration::from_millis(100);

/// Builds the source that a fleet lists its runners from.
type Source = fn() -> FleetSource;

/// A fleet's source and the token of its pool, or `None` when it names none.
type FleetRow = (Source, Option<&'static str>);

const GROUP: Source = || FleetSource::RunnerGroup("Default".to_owned());
const REPO: Source = || FleetSource::RepoRunners;

const POOL_A: &str = "token-a";
const POOL_B: &str = "token-b";

#[rstest]
#[case::the_run_token_when_the_pool_names_none(
    &[(REPO, None), (GROUP, None)]
)]
#[case::a_pool_token_for_each_fleet(
    &[(REPO, Some(POOL_A)), (GROUP, Some(POOL_B)), (REPO, Some(POOL_B))]
)]
#[case::pool_tokens_beside_the_run_token(
    &[(GROUP, Some(POOL_A)), (GROUP, None), (REPO, Some(POOL_B))]
)]
#[tokio::test(flavor = "multi_thread")]
async fn each_fleet_is_probed_with_its_own_token(#[case] fleets: &[FleetRow]) {
    let case = MockGithub::open_case();
    for token in [mock_github::TOKEN, POOL_A, POOL_B] {
        let runner = make_runner_example(1, token);
        let runners = make_list_answer("runners", &[runner], 1);
        let repo = case.repo_path(REPO_RUNNERS);
        case.serve_to(&repo, token, runners.clone()).await;
        let group = case.org_path(GROUP_RUNNERS);
        case.serve_to(&group, token, runners).await;
        let groups = case.org_path(GROUPS);
        case.serve_to(&groups, token, mock_github::RUNNER_GROUPS)
            .await;
    }
    let probes = fleets.iter().enumerate().map(|(index, (source, token))| {
        let token = token.map(SecretString::from);
        (
            index,
            RunnerFleet {
                probe: source(),
                token,
            },
        )
    });
    let github = case.github_client(mock_github::TOKEN);
    let answers = github.probe_fleets(probes, Duration::from_secs(10)).await;
    for (index, (_, token)) in fleets.iter().enumerate() {
        let named = token.unwrap_or(mock_github::TOKEN);
        let Some(ProbeResult::Runners(found)) = answers.get(&index) else {
            panic!("fleet {index} found no runners: {answers:?}");
        };
        assert_eq!(list_labels(found.clone()), [named]);
    }
}

#[rstest]
#[case::repository_refused(REPO, None, ProbeResult::Unavailable)]
#[case::group_refused(GROUP, None, ProbeResult::Unavailable)]
#[case::repository_stalled(
    REPO,
    Some(Duration::from_secs(2)),
    ProbeResult::Unavailable
)]
#[case::group_stalled(
    GROUP,
    Some(Duration::from_secs(2)),
    ProbeResult::Unavailable
)]
#[tokio::test(flavor = "multi_thread")]
async fn a_fleet_that_fails_or_outruns_its_deadline_counts_none_free(
    #[case] source: Source,
    #[case] stall: Option<Duration>,
    #[case] expected: ProbeResult,
) {
    let case = MockGithub::open_case();
    let runner = make_runner_example(1, "box");
    let body = make_list_answer("runners", &[runner], 1);
    for path in [case.repo_path(REPO_RUNNERS), case.org_path(GROUPS)] {
        match stall {
            Some(wait) => {
                case.serve_slowly(Method::GET, &path, wait, body.clone())
                    .await;
            }
            None => {
                case.serve_refusal(Method::GET, &path, 500).await;
            }
        }
    }
    let fleet = RunnerFleet {
        probe: source(),
        token: None,
    };
    let deadline = stall.map_or(PATIENT, |_| SHORT);
    let github = case.github_client(mock_github::TOKEN);
    let mut answers = github.probe_fleets([(0, fleet)], deadline).await;
    assert_eq!(answers.remove(&0), Some(expected));
}

#[rstest]
#[case::the_run_token_alone(&[(GROUP, None), (GROUP, None), (GROUP, None)], 0)]
#[case::beside_pool_tokens(
    &[
        (GROUP, None),
        (GROUP, Some(POOL_A)),
        (GROUP, None),
        (GROUP, Some(POOL_A)),
    ],
    1
)]
#[tokio::test(flavor = "multi_thread")]
async fn fleets_that_share_a_token_list_the_runner_groups_once(
    #[case] fleets: &[FleetRow],
    #[case] own_token_listings: usize,
) {
    let case = MockGithub::open_case();
    let mut listings = Vec::new();
    for token in [mock_github::TOKEN, POOL_A] {
        let runner = make_runner_example(1, token);
        let runners = make_list_answer("runners", &[runner], 1);
        let group = case.org_path(GROUP_RUNNERS);
        case.serve_to(&group, token, runners).await;
        let groups = case.org_path(GROUPS);
        let listing = case
            .serve_to(&groups, token, mock_github::RUNNER_GROUPS)
            .await;
        listings.push(listing);
    }
    let probes = fleets.iter().enumerate().map(|(index, (source, token))| {
        let token = token.map(SecretString::from);
        let probe = source();
        (index, RunnerFleet { probe, token })
    });
    let github = case.github_client(mock_github::TOKEN);
    let answers = github.probe_fleets(probes, Duration::from_secs(10)).await;
    assert_eq!(answers.len(), fleets.len());
    for (listing, calls) in listings.iter().zip([1, own_token_listings]) {
        listing.assert_calls_async(calls).await;
    }
}
