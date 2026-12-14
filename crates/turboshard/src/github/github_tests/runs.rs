//! Listings of a workflow's runs: whose runs they hold and how far they are
//! read.

use camino::Utf8PathBuf;
use httpmock::Method;
use rstest::rstest;

use super::{BUILD_FILE, BUILD_RUNS};
use crate::github::{NewestRuns, RunQuery};
use crate::lib_tests::helpers::mock_github::{
    self, MockGithub, make_list_answer, make_run_example,
};

/// The repository that a listed run's code came from, given this repository's
/// name, or `None` when it has been deleted.
type Head = fn(&str) -> Option<String>;

const OWN: Head = |own| Some(own.to_owned());
const SHOUTING: Head = |own| Some(own.to_uppercase());
const FORK: Head = |_| Some("stranger/octo-repo".to_owned());
const DELETED_FORK: Head = |_| None;

/// Returns a query for the runs of the build workflow.
fn query_build_runs(newest: Option<NewestRuns>) -> RunQuery {
    RunQuery {
        workflow: Utf8PathBuf::from(BUILD_FILE),
        newest,
        ..RunQuery::default()
    }
}

#[rstest]
#[case::own_and_fork(&[OWN, FORK, OWN], &[1, 3])]
#[case::the_mixed_case_name_github_uses(&[SHOUTING, FORK, OWN], &[1, 3])]
#[case::a_deleted_fork(&[DELETED_FORK, OWN, DELETED_FORK], &[2])]
#[case::only_other_repositories(&[FORK, DELETED_FORK], &[])]
#[tokio::test(flavor = "multi_thread")]
async fn only_runs_of_this_repositorys_own_code_are_listed(
    #[case] heads: &[Head],
    #[case] expected: &[u64],
) {
    let case = MockGithub::open_case();
    let own = case.repo_slug().to_string();
    let runs: Vec<_> = (1..)
        .zip(heads)
        .map(|(id, head)| make_run_example(id, head(&own).as_deref()))
        .collect();
    let body = make_list_answer("workflow_runs", &runs, runs.len());
    case.serve_body(&case.repo_path(BUILD_RUNS), body).await;
    let github = case.github_client(mock_github::TOKEN);
    let found = github.workflow_runs(&query_build_runs(None)).await.unwrap();
    let found: Vec<_> = found.into_iter().map(|run| run.id.0).collect();
    assert_eq!(found, expected);
}

#[rstest]
#[case::one(1, 1)]
#[case::just_under_a_page(99, 1)]
#[case::one_page(100, 1)]
#[case::just_over_a_page(101, 2)]
#[case::two_pages(200, 2)]
#[case::just_over_two_pages(201, 3)]
#[case::the_most_that_can_be_asked(255, 3)]
#[tokio::test(flavor = "multi_thread")]
async fn paging_stops_once_the_newest_runs_asked_for_are_in_hand(
    #[case] wanted: u8,
    #[case] pages: usize,
) {
    let case = MockGithub::open_case();
    let own = case.repo_slug().to_string();
    let mut served = Vec::new();
    for page in 1..=3_u64 {
        let runs: Vec<_> = (0..100)
            .map(|n| {
                make_run_example(
                    page.saturating_mul(1000).saturating_add(n),
                    Some(&own),
                )
            })
            .collect();
        let body = make_list_answer("workflow_runs", &runs, 300);
        let path = case.repo_path(BUILD_RUNS);
        served.push(
            case.add_route(Method::GET, &path, |when, then| {
                when.query_param("page", page.to_string())
                    .query_param("per_page", wanted.min(100).to_string());
                then.status(200).body(body);
            })
            .await,
        );
    }
    let github = case.github_client(mock_github::TOKEN);
    let query = query_build_runs(Some(NewestRuns(wanted)));
    let runs = github.workflow_runs(&query).await.unwrap();
    assert_eq!(runs.len(), pages.saturating_mul(100));
    for (index, mock) in served.iter().enumerate() {
        assert_eq!(mock.calls_async().await, usize::from(index < pages));
    }
}
