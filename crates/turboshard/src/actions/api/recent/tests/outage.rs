//! A listing that fails or stalls leaves the other one's runs.

use std::cmp::Reverse;
use std::time::Duration;

use bolero::check;
use bolero_generator::TypeGenerator;
use httpmock::Method;
use serde_json::Value;

use super::{BUDGET, RUNS, WORKFLOW};
use crate::actions::api::tests::support::{
    self, Block, Case, Example, Failure,
};
use crate::actions::api::{Branch, GitHubError, HttpStatus, WorkflowPath};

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
        let case = Case::open()?;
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
