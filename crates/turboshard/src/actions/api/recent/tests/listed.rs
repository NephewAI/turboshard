//! The newest three runs, from both listings.

use crate::tests::support::{Budget, Cases};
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
    self, Block, Case, Example, Failure,
};
use crate::actions::api::{Branch, Deadline, RunAttempt, RunId, WorkflowPath};

/// Where a listed run's code came from.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum Origin {
    /// This repository.
    Own,
    /// A pull request from a fork's `main`, listed by `branch=main` anyway.
    Fork,
}

/// A run in one of the two listings.
#[derive(Debug, Clone, Copy, TypeGenerator)]
struct Listed {
    /// Whether it was in the merge queue rather than on the default branch.
    queued: bool,
    /// Whose code it ran.
    origin: Origin,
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

    /// The run as GitHub lists it in the case's repository.
    fn json(self, index: usize, case: &Case) -> Value {
        let id = Self::number(index);
        let run = match self.origin {
            Origin::Own => Example::run(id, &case.slug().to_string()),
            Origin::Fork => Example::with(
                Example::json(support::FORK_RUN),
                [("id", Value::from(id))],
            ),
        };
        let at = DateTime::from_timestamp(i64::from(self.updated), 0);
        let stamp = at.map(|at| at.to_rfc3339_opts(SecondsFormat::Secs, true));
        let fields = [
            ("run_attempt", Value::from(self.attempt)),
            ("status", Value::from("completed")),
            ("updated_at", Value::from(stamp)),
        ];
        Example::with(run, fields)
    }

    /// Serves one listing: the queue's, or the default branch's pushes.
    async fn serve(runs: &[Self; 8], case: &Case, queued: bool) {
        let listed: Vec<Value> = runs
            .iter()
            .enumerate()
            .filter(|(_, run)| run.queued == queued)
            .map(|(index, run)| run.json(index, case))
            .collect();
        let body = Example::list("workflow_runs", &listed, listed.len());
        let filters = if queued {
            [("event", "merge_group"), ("status", "completed")]
        } else {
            [("event", "push"), ("branch", "main")]
        };
        case.route(Method::GET, &case.repo(RUNS), |when, then| {
            filters.into_iter().fold(when, |when, (name, value)| {
                when.query_param(name, value)
            });
            then.status(200).body(body);
        })
        .await;
    }

    /// The runs the lookup should offer: this repository's newest three.
    fn expected(runs: &[Self; 8]) -> Vec<RunRef> {
        let mut own: Vec<_> = runs
            .iter()
            .enumerate()
            .filter(|(_, run)| matches!(run.origin, Origin::Own))
            .map(|(index, run)| (run.updated, Self::number(index), run.attempt))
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
    async fn check(runs: &[Self; 8]) -> Result<(), Failure> {
        let case = Case::open()?;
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
        case.close().await;
        Ok(())
    }
}

/// How many cases the property below runs.
static LISTINGS: Budget = Budget::of(Cases::PLENTY);

#[tokio::test(flavor = "multi_thread")]
async fn the_newest_three_of_the_repositorys_own_runs_come_from_both_listings()
{
    check!().with_type::<[Listed; 8]>().for_each(|runs| {
        if !LISTINGS.spend() {
            return Ok(());
        }
        Block::on(Listed::check(runs))
    });
}
