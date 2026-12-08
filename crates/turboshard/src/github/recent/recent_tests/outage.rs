//! A listing that fails or stalls leaves the other one's runs.

use std::cmp::Reverse;
use std::time::Duration;

use bolero::check;
use bolero_generator::TypeGenerator;
use httpmock::Method;
use serde_json::Value;

use super::{BUDGET, RUNS, WORKFLOW};
use crate::github::GitHubError;
use crate::github::github_tests::helpers::mock_github::{
    self, ApiCase, Failure, block_on_case, make_list_answer, make_run_example,
    set_example_fields,
};
use camino::Utf8PathBuf;

/// What one of the two listings does when it is asked.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum ListingFate {
    /// The listing answers with two runs.
    Serves,
    /// The listing answers with a 500 status every time.
    Fails,
    /// The listing answers only after the time budget has passed.
    Stalls,
}

/// What both listings do, as a pair of fates.
#[derive(Debug, Clone, Copy, TypeGenerator)]
struct OutageCase {
    /// The fate of the listing of the default branch's pushes.
    pushed: ListingFate,
    /// The fate of the listing of the merge queue's runs.
    queued: ListingFate,
}

impl OutageCase {
    /// Serves one listing according to its fate, numbering its runs from
    /// `first`.
    async fn serve_listing(
        self,
        fate: ListingFate,
        first: u64,
        case: &ApiCase,
        queued: bool,
    ) {
        let runs: Vec<_> = (0..2)
            .map(|offset| {
                let id = first.saturating_add(offset);
                let run = make_run_example(id, &case.repo_slug().to_string());
                let stamp = format!("2020-01-0{id}T00:00:00Z");
                let fields = [
                    ("status", Value::from("completed")),
                    ("updated_at", Value::from(stamp)),
                ];
                set_example_fields(run, fields)
            })
            .collect();
        let body = make_list_answer("workflow_runs", &runs, runs.len());
        let refusal = r#"{"message":"boom"}"#.to_owned();
        let event = if queued { "merge_group" } else { "push" };
        let (status, delay) = match fate {
            ListingFate::Serves => (200, Duration::ZERO),
            ListingFate::Fails => (500, Duration::ZERO),
            ListingFate::Stalls => (200, Duration::from_secs(2)),
        };
        case.add_route(Method::GET, &case.repo_path(RUNS), |when, then| {
            when.query_param("event", event);
            then.status(status)
                .body(if status == 500 { refusal } else { body })
                .delay(delay);
        })
        .await;
    }

    /// Returns the ids of the runs that a listing offers when it serves, newest
    /// first.
    fn offered_runs(fate: ListingFate, first: u64) -> Vec<u64> {
        match fate {
            ListingFate::Serves => vec![first.saturating_add(1), first],
            ListingFate::Fails | ListingFate::Stalls => Vec::new(),
        }
    }

    /// Returns the ids that the lookup offers, newest first.
    fn expected_lookup(self) -> Vec<u64> {
        let both = [
            Self::offered_runs(self.pushed, 1),
            Self::offered_runs(self.queued, 3),
        ];
        let mut numbers = both.concat();
        numbers.sort_by_key(|id| Reverse(*id));
        numbers.truncate(3);
        numbers
    }

    /// Looks up the runs and checks that the working listing's runs survive the
    /// other listing's failure.
    async fn check_lookup_survives(self) -> Result<(), Failure> {
        let case = ApiCase::open_case()?;
        self.serve_listing(self.pushed, 1, &case, false).await;
        self.serve_listing(self.queued, 3, &case, true).await;
        let github = case.github_client(mock_github::TOKEN)?;
        let workflow = Utf8PathBuf::from(WORKFLOW);
        let main = "main".to_owned();
        let found = github.recent_runs(&workflow, &main, BUDGET).await;
        match found {
            Ok(runs) => {
                let numbers: Vec<_> =
                    runs.iter().map(|run| run.run.0).collect();
                assert_eq!(numbers, self.expected_lookup());
            }
            Err(error) => {
                assert!(self.expected_lookup().is_empty());
                assert!(matches!(
                    (self.pushed, error),
                    (ListingFate::Stalls, GitHubError::TimedOut(_))
                        | (ListingFate::Fails, GitHubError::Call(_))
                ));
            }
        }
        Ok(())
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_listing_that_fails_or_stalls_leaves_the_other_ones_runs() {
    check!()
        .with_type::<OutageCase>()
        .exhaustive()
        .for_each(|outage| block_on_case(outage.check_lookup_survives()));
}
