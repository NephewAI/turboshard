//! The newest runs of a workflow, from both listings, against a mock.

use std::time::Duration;

use camino::Utf8PathBuf;
use httpmock::Method;
use jiff::Timestamp;
use rstest::rstest;
use serde_json::Value;

use super::RunRef;
use crate::github::GitHubError;
use crate::github::github_tests::helpers::mock_github::{
    self, ApiCase, make_list_answer, make_run_example, set_example_fields,
};
use turboshard_plan::{RunAttempt, RunId};

/// The workflow file that every lookup asks about.
const WORKFLOW: &str = ".github/workflows/ci.yml";

/// The path of the runs listing of that workflow, below the repository's path.
const RUNS: &str = "/actions/workflows/.github%2Fworkflows%2Fci.yml/runs";

/// How long a lookup may take in all, as a deadline.
const BUDGET: Duration = Duration::from_millis(300);

/// A finished run that appears in one of the two listings.
#[derive(Debug, Clone, Copy)]
struct Listed {
    /// Whether the run was in the merge queue rather than on the default
    /// branch.
    queued: bool,
    /// The seconds after the epoch at which the run last changed.
    updated: i64,
    /// Which attempt of the run this is.
    attempt: u8,
}

const fn pushed(updated: i64, attempt: u8) -> Listed {
    Listed {
        queued: false,
        updated,
        attempt,
    }
}

const fn queued(updated: i64, attempt: u8) -> Listed {
    Listed {
        queued: true,
        updated,
        attempt,
    }
}

/// How one listing answers when it is asked.
#[derive(Debug, Clone, Copy)]
struct Fate {
    /// The status of the answer.
    status: u16,
    /// How long the server holds the answer back.
    delay: Duration,
}

const SERVES: Fate = Fate {
    status: 200,
    delay: Duration::ZERO,
};
const FAILS: Fate = Fate {
    status: 500,
    delay: Duration::ZERO,
};
const STALLS: Fate = Fate {
    status: 200,
    delay: Duration::from_secs(2),
};

/// Serves the merge queue's listing or the default branch's pushes, with the
/// runs `listed`.
async fn serve_listing(
    case: &ApiCase,
    queued: bool,
    fate: Fate,
    listed: &[Value],
) {
    let (event, name, value) = if queued {
        ("merge_group", "status", "completed")
    } else {
        ("push", "branch", "main")
    };
    let body = if fate.status == 200 {
        make_list_answer("workflow_runs", listed, listed.len())
    } else {
        r#"{"message":"boom"}"#.to_owned()
    };
    case.add_route(Method::GET, &case.repo_path(RUNS), |when, then| {
        when.query_param("event", event).query_param(name, value);
        then.status(fate.status).body(body).delay(fate.delay);
    })
    .await;
}

/// Builds the finished run numbered `id`, last changed at `updated` seconds.
fn finished_run(case: &ApiCase, id: u64, updated: i64, attempt: u8) -> Value {
    let own = case.repo_slug().to_string();
    let stamp = Timestamp::from_second(updated).unwrap().to_string();
    let fields = [
        ("run_attempt", Value::from(attempt)),
        ("status", Value::from("completed")),
        ("updated_at", Value::from(stamp)),
    ];
    set_example_fields(make_run_example(id, Some(&own)), fields)
}

#[rstest]
#[case::the_newest_of_either_listing(
    &[pushed(10, 1), queued(30, 1), pushed(20, 2), queued(40, 3), pushed(5, 1)],
    &[(4, 3), (2, 1), (3, 2)]
)]
#[case::ties_go_to_the_higher_run_id(
    &[pushed(7, 1), queued(7, 1), pushed(7, 2)],
    &[(3, 2), (2, 1), (1, 1)]
)]
#[case::fewer_than_three(&[queued(1, 1), pushed(2, 1)], &[(2, 1), (1, 1)])]
#[case::only_the_merge_queue(&[queued(3, 1), queued(1, 2)], &[(1, 1), (2, 2)])]
#[case::no_runs(&[], &[])]
#[tokio::test(flavor = "multi_thread")]
async fn the_newest_three_runs_come_from_both_listings(
    #[case] runs: &[Listed],
    #[case] expected: &[(u64, u32)],
) {
    let case = ApiCase::open_case();
    for queued in [false, true] {
        let listed: Vec<_> = (1..)
            .zip(runs)
            .filter(|(_, run)| run.queued == queued)
            .map(|(id, run)| finished_run(&case, id, run.updated, run.attempt))
            .collect();
        serve_listing(&case, queued, SERVES, &listed).await;
    }
    let github = case.github_client(mock_github::TOKEN);
    let workflow = Utf8PathBuf::from(WORKFLOW);
    let found = github
        .recent_runs(&workflow, "main", Duration::from_secs(10))
        .await
        .unwrap();
    let expected: Vec<_> = expected
        .iter()
        .map(|(id, attempt)| RunRef {
            run: RunId(*id),
            attempt: RunAttempt(*attempt),
        })
        .collect();
    assert_eq!(found, expected);
}

#[rstest]
#[case::both_serve(SERVES, SERVES, Ok(vec![4, 3, 2]))]
#[case::the_queue_fails(SERVES, FAILS, Ok(vec![2, 1]))]
#[case::the_queue_stalls(SERVES, STALLS, Ok(vec![2, 1]))]
#[case::the_pushes_fail(FAILS, SERVES, Ok(vec![4, 3]))]
#[case::the_pushes_stall(STALLS, SERVES, Ok(vec![4, 3]))]
#[case::both_fail(
    FAILS,
    FAILS,
    Err("the GitHub call failed; check the token and its permissions")
)]
#[case::both_stall(STALLS, STALLS, Err("GitHub took longer than 300ms"))]
#[case::the_pushes_fail_and_the_queue_stalls(
    FAILS,
    STALLS,
    Err("the GitHub call failed; check the token and its permissions")
)]
#[case::the_pushes_stall_and_the_queue_fails(
    STALLS,
    FAILS,
    Err("GitHub took longer than 300ms")
)]
#[tokio::test(flavor = "multi_thread")]
async fn a_listing_that_fails_or_stalls_leaves_the_other_ones_runs(
    #[case] pushes: Fate,
    #[case] queue: Fate,
    #[case] expected: Result<Vec<u64>, &str>,
) {
    let case = ApiCase::open_case();
    for (queued, fate, first) in [(false, pushes, 1_u64), (true, queue, 3)] {
        let runs: Vec<_> = (first..first.saturating_add(2))
            .map(|id| finished_run(&case, id, i64::try_from(id).unwrap(), 1))
            .collect();
        serve_listing(&case, queued, fate, &runs).await;
    }
    let github = case.github_client(mock_github::TOKEN);
    let workflow = Utf8PathBuf::from(WORKFLOW);
    let found = github.recent_runs(&workflow, "main", BUDGET).await;
    let found: Result<Vec<_>, GitHubError> =
        found.map(|runs| runs.iter().map(|run| run.run.0).collect());
    assert_eq!(
        found.map_err(|error| error.to_string()),
        expected.map_err(str::to_owned)
    );
}
