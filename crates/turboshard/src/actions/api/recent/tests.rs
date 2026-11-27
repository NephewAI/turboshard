//! The newest runs of a workflow, from both listings, against a mock.

use std::cmp::Reverse;
use std::time::Duration;

use bolero::check;
use bolero_generator::TypeGenerator;
use chrono::{DateTime, SecondsFormat};
use httpmock::Method;
use serde_json::Value;

use super::RunRef;
use crate::actions::api::tests::support::{
    self, Block, Case, Example, Failure,
};
use crate::actions::api::{
    Branch, Deadline, GitHubError, RunAttempt, RunId, WorkflowPath,
};

/// The workflow every lookup asks about.
const WORKFLOW: &str = ".github/workflows/ci.yml";

/// The runs listing, below the case prefix.
const RUNS: &str = "/repos/o/r/actions/runs";

/// A run in one of the two listings.
#[derive(Debug, Clone, Copy, TypeGenerator)]
struct Listed {
    /// Whether it was in the merge queue rather than on the default branch.
    queued: bool,
    /// Whether it ran the workflow the lookup asks about.
    same_workflow: bool,
    /// Seconds after an arbitrary start that it last changed.
    updated: u16,
    /// Which attempt it was.
    #[generator(1..=3)]
    attempt: u8,
}

impl Listed {
    /// The run's number, from its place in the list.
    fn number(index: usize) -> u64 {
        u64::try_from(index.saturating_add(1)).unwrap_or(0)
    }

    /// The run as GitHub lists it.
    fn json(self, index: usize) -> Value {
        let run = Example::first(support::WORKFLOW_RUNS, "workflow_runs");
        let at = DateTime::from_timestamp(i64::from(self.updated), 0);
        let stamp = at.map(|at| at.to_rfc3339_opts(SecondsFormat::Secs, true));
        let path = if self.same_workflow {
            format!("{WORKFLOW}@refs/heads/main")
        } else {
            ".github/workflows/other.yml".to_owned()
        };
        let fields = [
            ("id", Value::from(Self::number(index))),
            ("run_attempt", Value::from(self.attempt)),
            ("status", Value::from("completed")),
            ("path", Value::from(path)),
            ("updated_at", Value::from(stamp)),
        ];
        Example::with(run, fields)
    }

    /// Serves one listing: the queue's, or the default branch's.
    async fn serve(runs: &[Self; 8], case: &Case, queued: bool) {
        let listed: Vec<Value> = runs
            .iter()
            .enumerate()
            .filter(|(_, run)| run.queued == queued)
            .map(|(index, run)| run.json(index))
            .collect();
        let body = Example::list("workflow_runs", &listed, listed.len());
        let (name, value) = if queued {
            ("event", "merge_group")
        } else {
            ("branch", "main")
        };
        case.route(Method::GET, RUNS, |when, then| {
            when.query_param("status", "completed")
                .query_param(name, value);
            then.status(200).body(body);
        })
        .await;
    }

    /// The runs the lookup should offer: the workflow's newest three.
    fn expected(runs: &[Self; 8]) -> Vec<RunRef> {
        let mut same: Vec<_> = runs
            .iter()
            .enumerate()
            .filter(|(_, run)| run.same_workflow)
            .map(|(index, run)| (run.updated, Self::number(index), run.attempt))
            .collect();
        same.sort_by_key(|run| Reverse((run.0, run.1)));
        same.into_iter()
            .take(3)
            .map(|(_, number, attempt)| RunRef {
                run: RunId(number),
                attempt: RunAttempt(u32::from(attempt)),
            })
            .collect()
    }

    /// Looks the runs up and checks them against what was served.
    async fn check(runs: &[Self; 8]) -> Result<(), Failure> {
        let case = Case::open();
        Self::serve(runs, &case, false).await;
        Self::serve(runs, &case, true).await;
        let github = case.github(support::TOKEN)?;
        let found = github
            .recent_runs(
                &WorkflowPath(WORKFLOW.to_owned()),
                &Branch("main".to_owned()),
                Deadline(Duration::from_secs(10)),
            )
            .await?;
        assert_eq!(found, Self::expected(runs));
        Ok(())
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn the_newest_three_of_the_workflow_come_from_both_listings() {
    check!()
        .with_type::<[Listed; 8]>()
        .for_each(|runs| Block::on(Listed::check(runs)));
}

/// A lookup whose server answers after its budget.
struct Stalled;

impl Stalled {
    /// Looks up against a stalled server and returns the answer.
    async fn lookup() -> Result<Vec<RunRef>, Failure> {
        let case = Case::open();
        let empty = Example::list("workflow_runs", &[], 0);
        case.serve_slowly(RUNS, Duration::from_secs(2), empty).await;
        let github = case.github(support::TOKEN)?;
        Ok(github
            .recent_runs(
                &WorkflowPath(WORKFLOW.to_owned()),
                &Branch("main".to_owned()),
                Deadline(Duration::from_millis(200)),
            )
            .await?)
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_lookup_that_outruns_its_budget_is_timed_out() {
    check!().with_type::<bool>().exhaustive().for_each(|_| {
        let answer = Block::on(Stalled::lookup());
        let budget = Deadline(Duration::from_millis(200));
        let late = GitHubError::TimedOut(budget);
        let failed = answer.err().map(|error| error.to_string());
        assert_eq!(failed, Some(late.to_string()));
    });
}
