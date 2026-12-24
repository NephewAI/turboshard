//! The newest runs of a workflow, from the three listings, against a mock.

use camino::Utf8PathBuf;
use httpmock::Method;
use jiff::Timestamp;
use rstest::rstest;
use serde_json::Value;

use super::{BranchEvent, BranchRuns, RecentScope, RecentTier, RunRef};
use crate::github::GitHubError;
use crate::lib_tests::helpers::mock_github::{
    self, MockGithub, make_list_answer, make_run_example, set_example_fields,
};
use turboshard_plan::{RunAttempt, RunId};

/// The workflow file that every lookup asks about.
const WORKFLOW: &str = ".github/workflows/ci.yml";

/// The path of the runs listing of that workflow, below the repository's path.
const RUNS: &str = "/actions/workflows/.github%2Fworkflows%2Fci.yml/runs";

/// A finished run that appears in one of the three listings.
#[derive(Debug, Clone, Copy)]
struct Listed {
    /// The listing the run appears in.
    tier: RecentTier,
    /// The seconds after the epoch at which the run last changed.
    updated: i64,
    /// Which attempt of the run this is.
    attempt: u8,
}

const fn own(updated: i64, attempt: u8) -> Listed {
    Listed {
        tier: RecentTier::ThisBranch,
        updated,
        attempt,
    }
}

const fn pushed(updated: i64, attempt: u8) -> Listed {
    Listed {
        tier: RecentTier::DefaultBranch,
        updated,
        attempt,
    }
}

const fn queued(updated: i64, attempt: u8) -> Listed {
    Listed {
        tier: RecentTier::MergeQueue,
        updated,
        attempt,
    }
}

/// How one listing answers when it is asked: the status of the answer.
#[derive(Debug, Clone, Copy)]
struct Fate {
    status: u16,
}

const SERVES: Fate = Fate { status: 200 };
const FAILS: Fate = Fate { status: 500 };

/// The branch whose runs are the current pull request's.
const OWN_BRANCH: &str = "feature";

/// Gives the scope of a lookup, with the own branch's listing when `asks_own`.
fn scope_of(asks_own: bool, current: u64) -> RecentScope {
    RecentScope {
        workflow: Utf8PathBuf::from(WORKFLOW),
        default_branch: "main".to_owned(),
        own: asks_own.then(|| BranchRuns {
            event: BranchEvent::PullRequest,
            branch: OWN_BRANCH.to_owned(),
        }),
        base: None,
        current: RunId(current),
    }
}

/// The base branch of the pull request that a lookup is for.
const BASE_BRANCH: &str = "stack";

/// Serves the listing of `tier` with the runs `listed`.
async fn serve_listing(
    case: MockGithub,
    tier: RecentTier,
    fate: Fate,
    listed: &[Value],
) {
    let (event, name, value) = match tier {
        RecentTier::ThisBranch => (Some("pull_request"), "branch", OWN_BRANCH),
        RecentTier::BaseBranch => (None, "branch", BASE_BRANCH),
        RecentTier::DefaultBranch => (Some("push"), "branch", "main"),
        RecentTier::MergeQueue => (Some("merge_group"), "status", "completed"),
    };
    let body = if fate.status == 200 {
        make_list_answer("workflow_runs", listed, listed.len())
    } else {
        r#"{"message":"boom"}"#.to_owned()
    };
    case.add_route(Method::GET, &case.repo_path(RUNS), |when, then| {
        let when = when.query_param(name, value).query_param("per_page", "3");
        if let Some(event) = event {
            when.query_param("event", event);
        }
        then.status(fate.status).body(body);
    })
    .await;
}

/// Builds the finished run numbered `id`, last changed at `updated` seconds.
fn finished_run(case: MockGithub, id: u64, updated: i64, attempt: u8) -> Value {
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
#[case::tiers_in_order_each_newest_first(
    &[pushed(10, 1), queued(30, 1), own(20, 2), pushed(25, 3), own(5, 1)],
    true,
    0,
    &[(3, 2), (4, 3), (2, 1), (5, 1), (1, 1)]
)]
#[case::ties_go_to_the_higher_run_id(
    &[own(7, 1), own(7, 2), pushed(7, 1)],
    true,
    0,
    &[(2, 2), (3, 1), (1, 1)]
)]
#[case::the_current_run_is_left_out(
    &[own(1, 1), own(2, 1), pushed(3, 1)],
    true,
    2,
    &[(1, 1), (3, 1)]
)]
#[case::no_own_scope_skips_that_listing(
    &[own(1, 1), pushed(2, 1)],
    false,
    0,
    &[(2, 1)]
)]
#[case::each_tier_offers_three(
    &[own(1, 1), own(2, 1), own(3, 1), own(4, 1), queued(5, 1)],
    true,
    0,
    &[(3, 1), (5, 1), (2, 1), (1, 1)]
)]
#[case::only_the_merge_queue(
    &[queued(3, 1), queued(1, 2)],
    true,
    0,
    &[(1, 1), (2, 2)]
)]
#[case::no_runs(&[], true, 0, &[])]
#[tokio::test(flavor = "multi_thread")]
async fn the_newest_run_of_every_tier_comes_before_the_second_newest(
    #[case] runs: &[Listed],
    #[case] asks_own: bool,
    #[case] current: u64,
    #[case] expected: &[(u64, u32)],
) {
    let case = MockGithub::open_case();
    for tier in [
        RecentTier::ThisBranch,
        RecentTier::DefaultBranch,
        RecentTier::MergeQueue,
    ] {
        let mut listed: Vec<_> = (1..)
            .zip(runs)
            .filter(|(_, run)| run.tier == tier)
            .map(|(id, run)| finished_run(case, id, run.updated, run.attempt))
            .collect();
        listed.truncate(3);
        serve_listing(case, tier, SERVES, &listed).await;
    }
    let github = case.github_client(mock_github::TOKEN);
    let scope = scope_of(asks_own, current);
    let found = github.recent_runs(&scope).await.unwrap();
    let found: Vec<_> = found.iter().map(|found| found.run).collect();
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
#[case::all_serve(SERVES, SERVES, SERVES, Ok(vec![2, 4, 6, 1, 3, 5]))]
#[case::the_own_branch_fails(FAILS, SERVES, SERVES, Ok(vec![4, 6, 3, 5]))]
#[case::the_pushes_fail(SERVES, FAILS, SERVES, Ok(vec![2, 6, 1, 5]))]
#[case::the_queue_fails(SERVES, SERVES, FAILS, Ok(vec![2, 4, 1, 3]))]
#[case::all_fail(
    FAILS,
    FAILS,
    FAILS,
    Err("the GitHub call failed; check the token and its permissions")
)]
#[tokio::test(flavor = "multi_thread")]
async fn a_listing_that_fails_leaves_the_other_ones_runs(
    #[case] own_branch: Fate,
    #[case] pushes: Fate,
    #[case] queue: Fate,
    #[case] expected: Result<Vec<u64>, &str>,
) {
    let case = MockGithub::open_case();
    let listings = [
        (RecentTier::ThisBranch, own_branch, 1_u64),
        (RecentTier::DefaultBranch, pushes, 3),
        (RecentTier::MergeQueue, queue, 5),
    ];
    for (tier, fate, first) in listings {
        let runs: Vec<_> = (first..first.saturating_add(2))
            .map(|id| finished_run(case, id, i64::try_from(id).unwrap(), 1))
            .collect();
        serve_listing(case, tier, fate, &runs).await;
    }
    let github = case.github_client(mock_github::TOKEN);
    let found = github.recent_runs(&scope_of(true, 0)).await;
    let found: Result<Vec<_>, GitHubError> =
        found.map(|runs| runs.iter().map(|run| run.run.run.0).collect());
    assert_eq!(
        found.map_err(|error| error.to_string()),
        expected.map_err(str::to_owned)
    );
}

const fn based(updated: i64, attempt: u8) -> Listed {
    Listed {
        tier: RecentTier::BaseBranch,
        updated,
        attempt,
    }
}

#[rstest]
#[case::between_this_branch_and_the_default(
    &[pushed(9, 1), based(5, 1), own(1, 1), queued(7, 1)],
    true,
    &[(3, 1), (2, 1), (1, 1), (4, 1)]
)]
#[case::when_this_branch_has_none(
    &[based(5, 1), pushed(9, 1)],
    true,
    &[(1, 1), (2, 1)]
)]
#[case::each_base_run_newest_first(
    &[based(1, 1), based(3, 1), based(2, 1)],
    true,
    &[(2, 1), (3, 1), (1, 1)]
)]
#[case::no_base_scope_skips_that_listing(
    &[based(5, 1), pushed(9, 1)],
    false,
    &[(2, 1)]
)]
#[tokio::test(flavor = "multi_thread")]
async fn the_base_branch_comes_after_this_branch_and_before_the_default(
    #[case] runs: &[Listed],
    #[case] asks_base: bool,
    #[case] expected: &[(u64, u32)],
) {
    let case = MockGithub::open_case();
    for tier in [
        RecentTier::ThisBranch,
        RecentTier::BaseBranch,
        RecentTier::DefaultBranch,
        RecentTier::MergeQueue,
    ] {
        let listed: Vec<_> = (1..)
            .zip(runs)
            .filter(|(_, run)| run.tier == tier)
            .map(|(id, run)| finished_run(case, id, run.updated, run.attempt))
            .collect();
        serve_listing(case, tier, SERVES, &listed).await;
    }
    let github = case.github_client(mock_github::TOKEN);
    let mut scope = scope_of(true, 0);
    scope.base = asks_base.then(|| BASE_BRANCH.to_owned());
    let found = github.recent_runs(&scope).await.unwrap();
    let found: Vec<_> = found.iter().map(|found| found.run).collect();
    let expected: Vec<_> = expected
        .iter()
        .map(|(id, attempt)| RunRef {
            run: RunId(*id),
            attempt: RunAttempt(*attempt),
        })
        .collect();
    assert_eq!(found, expected);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_failed_base_listing_leaves_the_other_ones_runs() {
    let case = MockGithub::open_case();
    let own = [finished_run(case, 1, 1, 1)];
    serve_listing(case, RecentTier::ThisBranch, SERVES, &own).await;
    serve_listing(case, RecentTier::BaseBranch, FAILS, &[]).await;
    serve_listing(case, RecentTier::DefaultBranch, SERVES, &[]).await;
    serve_listing(case, RecentTier::MergeQueue, SERVES, &[]).await;
    let github = case.github_client(mock_github::TOKEN);
    let mut scope = scope_of(true, 0);
    scope.base = Some(BASE_BRANCH.to_owned());
    let found = github.recent_runs(&scope).await.unwrap();
    assert_eq!(found.len(), 1);
}
