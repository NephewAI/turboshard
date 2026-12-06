//! The newest three runs, from both listings.

use crate::tests::support::CaseBudget;
use std::cmp::Reverse;
use std::time::Duration;

use bolero::check;
use bolero_generator::TypeGenerator;
use chrono::{DateTime, SecondsFormat};
use httpmock::Method;
use serde_json::Value;

use super::{RUNS, WORKFLOW};
use crate::actions::api::recent::RunRef;
use crate::actions::api::tests::support::{
    self, ApiCase, Failure, block_on_case, make_list_answer, make_run_example,
    set_example_fields,
};
use crate::actions::api::{CallDeadline, WorkflowPath};
use turboshard_plan::{RunAttempt, RunId};

/// Where a listed run's code came from.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum ListedOrigin {
    /// This repository.
    Own,
    /// A pull request from a fork's `main`, listed by `branch=main` anyway.
    Fork,
}

/// A run in one of the two listings.
#[derive(Debug, Clone, Copy, TypeGenerator)]
struct ListedRun {
    /// Whether it was in the merge queue rather than on the default branch.
    queued: bool,
    /// Whose code it ran.
    origin: ListedOrigin,
    /// Seconds after an arbitrary start that it last changed.
    updated: u16,
    /// Which attempt it was.
    #[generator(1..=3)]
    attempt: u8,
}

impl ListedRun {
    /// The run's number, from its place in the list.
    fn run_number(index: usize) -> u64 {
        u64::try_from(index.saturating_add(1)).unwrap_or(0)
    }

    /// The run as GitHub lists it in the case's repository.
    fn run_json(self, index: usize, case: &ApiCase) -> Value {
        let id = Self::run_number(index);
        let run = match self.origin {
            ListedOrigin::Own => {
                make_run_example(id, &case.repo_slug().to_string())
            }
            ListedOrigin::Fork => make_run_example(id, "stranger/octo-repo"),
        };
        let at = DateTime::from_timestamp(i64::from(self.updated), 0);
        let stamp = at.map(|at| at.to_rfc3339_opts(SecondsFormat::Secs, true));
        let fields = [
            ("run_attempt", Value::from(self.attempt)),
            ("status", Value::from("completed")),
            ("updated_at", Value::from(stamp)),
        ];
        set_example_fields(run, fields)
    }

    /// Serves one listing: the queue's, or the default branch's pushes.
    async fn serve_listing(runs: &[Self; 8], case: &ApiCase, queued: bool) {
        let listed: Vec<Value> = runs
            .iter()
            .enumerate()
            .filter(|(_, run)| run.queued == queued)
            .map(|(index, run)| run.run_json(index, case))
            .collect();
        let body = make_list_answer("workflow_runs", &listed, listed.len());
        let filters = if queued {
            [("event", "merge_group"), ("status", "completed")]
        } else {
            [("event", "push"), ("branch", "main")]
        };
        case.add_route(Method::GET, &case.repo_path(RUNS), |when, then| {
            filters.into_iter().fold(when, |when, (name, value)| {
                when.query_param(name, value)
            });
            then.status(200).body(body);
        })
        .await;
    }

    /// The runs the lookup should offer: this repository's newest three.
    fn expected_runs(runs: &[Self; 8]) -> Vec<RunRef> {
        let mut own: Vec<_> = runs
            .iter()
            .enumerate()
            .filter(|(_, run)| matches!(run.origin, ListedOrigin::Own))
            .map(|(index, run)| {
                (run.updated, Self::run_number(index), run.attempt)
            })
            .collect();
        own.sort_by_key(|run| Reverse((run.0, run.1)));
        own.into_iter()
            .take(3)
            .map(|(_, number, attempt)| RunRef {
                run: RunId(number),
                attempt: RunAttempt(u32::from(attempt)),
            })
            .collect()
    }

    /// Looks the runs up and checks them against what was served.
    async fn check_lookup(runs: &[Self; 8]) -> Result<(), Failure> {
        let case = ApiCase::open_case()?;
        Self::serve_listing(runs, &case, false).await;
        Self::serve_listing(runs, &case, true).await;
        let github = case.github_client(support::TOKEN)?;
        let found = github
            .recent_runs(
                &WorkflowPath(WORKFLOW.to_owned()),
                "main",
                CallDeadline(Duration::from_secs(10)),
            )
            .await?;
        assert_eq!(found, Self::expected_runs(runs));
        case.close_case().await;
        Ok(())
    }
}

/// How many cases the property below runs.
static LISTINGS: CaseBudget = CaseBudget::with_many_cases();

#[tokio::test(flavor = "multi_thread")]
async fn the_newest_three_of_the_repositorys_own_runs_come_from_both_listings()
{
    check!().with_type::<[ListedRun; 8]>().for_each(|runs| {
        if !LISTINGS.spend_case() {
            return Ok(());
        }
        block_on_case(ListedRun::check_lookup(runs))
    });
}
