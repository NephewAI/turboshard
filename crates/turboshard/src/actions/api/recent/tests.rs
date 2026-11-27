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
    Branch, Deadline, GitHubError, HttpStatus, RunAttempt, RunId, WorkflowPath,
};

/// The workflow every lookup asks about.
const WORKFLOW: &str = ".github/workflows/ci.yml";

/// The runs listing of that workflow, below the repository.
const RUNS: &str = "/actions/workflows/.github%2Fworkflows%2Fci.yml/runs";

/// How long a lookup may take in all.
const BUDGET: Deadline = Deadline(Duration::from_millis(300));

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
        case.close().await;
        Ok(())
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn the_newest_three_of_the_repositorys_own_runs_come_from_both_listings()
{
    check!()
        .with_type::<[Listed; 8]>()
        .for_each(|runs| Block::on(Listed::check(runs)));
}

/// What one of the two listings does.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum Fate {
    /// Answers with two runs.
    Serves,
    /// Answers 500 every time.
    Fails,
    /// Answers after the budget has passed.
    Stalls,
}

/// What both listings do.
#[derive(Debug, Clone, Copy, TypeGenerator)]
struct Outage {
    /// The default branch's pushes.
    pushed: Fate,
    /// The merge queue's runs.
    queued: Fate,
}

impl Outage {
    /// Serves one listing its fate; its runs are numbered from `first`.
    async fn serve(self, fate: Fate, first: u64, case: &Case, queued: bool) {
        let runs: Vec<_> = (0..2)
            .map(|offset| {
                let id = first.saturating_add(offset);
                let run = Example::run(id, &case.slug().to_string());
                let stamp = format!("2020-01-0{id}T00:00:00Z");
                let fields = [
                    ("status", Value::from("completed")),
                    ("updated_at", Value::from(stamp)),
                ];
                Example::with(run, fields)
            })
            .collect();
        let body = Example::list("workflow_runs", &runs, runs.len());
        let event = if queued { "merge_group" } else { "push" };
        let (status, delay) = match fate {
            Fate::Serves => (200, Duration::ZERO),
            Fate::Fails => (500, Duration::ZERO),
            Fate::Stalls => (200, Duration::from_secs(2)),
        };
        case.route(Method::GET, &case.repo(RUNS), |when, then| {
            when.query_param("event", event);
            then.status(status).body(body).delay(delay);
        })
        .await;
    }

    /// The numbers of the runs a listing offers when it serves, newest first.
    fn offered(fate: Fate, first: u64) -> Vec<u64> {
        match fate {
            Fate::Serves => vec![first.saturating_add(1), first],
            Fate::Fails | Fate::Stalls => Vec::new(),
        }
    }

    /// The error the pushes listing ends in, which the lookup reports.
    fn error(fate: Fate) -> GitHubError {
        match fate {
            Fate::Stalls => GitHubError::TimedOut(BUDGET),
            Fate::Serves | Fate::Fails => GitHubError::Status(HttpStatus(500)),
        }
    }

    /// Looks up and checks the working listing's runs survive the other.
    async fn check(self) -> Result<(), Failure> {
        let case = Case::open();
        self.serve(self.pushed, 1, &case, false).await;
        self.serve(self.queued, 3, &case, true).await;
        let github = case.github(support::TOKEN)?;
        let workflow = WorkflowPath(WORKFLOW.to_owned());
        let main = Branch("main".to_owned());
        let found = github.recent_runs(&workflow, &main, BUDGET).await;
        let mut expected = Self::offered(self.pushed, 1);
        expected.extend(Self::offered(self.queued, 3));
        expected.sort_by_key(|id| Reverse(*id));
        match found {
            Ok(runs) => {
                let numbers: Vec<_> =
                    runs.iter().map(|run| run.run.0).collect();
                assert_eq!(
                    numbers,
                    expected.into_iter().take(3).collect::<Vec<_>>()
                );
            }
            Err(error) => {
                assert!(expected.is_empty());
                assert_eq!(
                    error.to_string(),
                    Self::error(self.pushed).to_string()
                );
            }
        }
        Ok(())
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_listing_that_fails_or_stalls_leaves_the_other_ones_runs() {
    check!()
        .with_type::<Outage>()
        .exhaustive()
        .for_each(|outage| Block::on(outage.check()));
}
