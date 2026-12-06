//! A fleet that fails, or outruns its deadline, counts none free.

use crate::tests::support::CaseBudget;
use std::time::Duration;

use bolero::check;

use super::tokens::{TokenKind, TokenPlan};
use super::{GROUPS, REPO_RUNNERS};
use crate::actions::api::CallDeadline;
use crate::actions::api::fleet::FleetAnswer;
use crate::actions::api::tests::support::{
    self, ApiCase, Failure, block_on_case, make_list_answer,
    make_runner_example,
};

/// A deadline a failing probe never nears, even in a slow build.
const PATIENT: CallDeadline = CallDeadline(Duration::from_secs(30));

/// A deadline a stalled probe outruns.
const SHORT: CallDeadline = CallDeadline(Duration::from_millis(100));

impl TokenKind {
    /// Probes a fleet of this kind against servers that all fail or stall.
    async fn probe_failing_fleet(
        self,
        stall: Option<Duration>,
    ) -> Result<FleetAnswer, Failure> {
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
        let github = case.github_client(support::TOKEN)?;
        let mut answers = github
            .probe_fleets([(0, plan.fleet_for_plan())], deadline)
            .await;
        Ok(answers.remove(&0).unwrap_or(FleetAnswer::Failed))
    }
}

/// How many cases the property below runs.
static FAILURES: CaseBudget = CaseBudget::with_many_cases();

#[tokio::test(flavor = "multi_thread")]
async fn a_fleet_that_fails_is_none_free_not_an_error() {
    check!().with_type::<TokenKind>().for_each(|kind| {
        if !FAILURES.spend_case() {
            return Ok(());
        }
        let answer = block_on_case(kind.probe_failing_fleet(None))?;
        assert_eq!(answer, FleetAnswer::Failed);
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
            assert_eq!(answer, FleetAnswer::TimedOut);
            Ok::<_, Failure>(())
        });
}
