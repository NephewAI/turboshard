//! A fleet that fails, or outruns its deadline, counts none free.

use std::time::Duration;

use bolero::check;

use super::tokens::{TokenKind, TokenPlan};
use super::{GROUPS, REPO_RUNNERS};
use crate::github::github_tests::PATIENT;
use crate::github::github_tests::helpers::mock_github::{
    self, ApiCase, Failure, block_on_case, make_list_answer,
    make_runner_example,
};
use turboshard_plan::ProbeResult;

/// A deadline that a stalled probe outruns.
const SHORT: Duration = Duration::from_millis(100);

impl TokenKind {
    /// Probes a fleet of this kind against servers that all fail or stall, and
    /// checks that no runner counts as free.
    async fn probe_failing_fleet(
        self,
        stall: Option<Duration>,
    ) -> Result<ProbeResult, Failure> {
        let case = ApiCase::open_case()?;
        let body =
            make_list_answer("runners", &[make_runner_example(1, "box")], 1);
        for path in [case.repo_path(REPO_RUNNERS), case.org_path(GROUPS)] {
            match stall {
                Some(wait) => {
                    let get = httpmock::Method::GET;
                    case.serve_slowly(get, &path, wait, body.clone()).await;
                }
                None => {
                    case.serve_refusal(httpmock::Method::GET, &path, 500).await;
                }
            }
        }
        let plan = TokenPlan {
            kind: self,
            token: None,
        };
        let deadline = stall.map_or(PATIENT, |_| SHORT);
        let github = case.github_client(mock_github::TOKEN)?;
        let mut answers = github
            .probe_fleets([(0, plan.fleet_for_plan())], deadline)
            .await;
        Ok(answers.remove(&0).unwrap_or(ProbeResult::Failed))
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_fleet_that_fails_is_none_free_not_an_error() {
    check!()
        .with_type::<TokenKind>()
        .exhaustive()
        .for_each(|kind| {
            let answer = block_on_case(kind.probe_failing_fleet(None))?;
            assert_eq!(answer, ProbeResult::Failed);
            Ok::<_, Failure>(())
        });
}

#[tokio::test(flavor = "multi_thread")]
async fn a_fleet_that_outruns_its_deadline_is_timed_out() {
    check!()
        .with_type::<TokenKind>()
        .exhaustive()
        .for_each(|kind| {
            let stall = Some(Duration::from_secs(2));
            let answer = block_on_case(kind.probe_failing_fleet(stall))?;
            assert_eq!(answer, ProbeResult::TimedOut);
            Ok::<_, Failure>(())
        });
}
