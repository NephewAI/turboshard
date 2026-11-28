//! A fleet that fails, or outruns its deadline, counts none free.

use crate::tests::support::{Budget, Cases};
use std::time::Duration;

use bolero::check;

use super::tokens::{Kind, Plan};
use super::{GROUPS, REPO_RUNNERS};
use crate::actions::api::Deadline;
use crate::actions::api::fleet::FleetAnswer;
use crate::actions::api::tests::support::{
    self, Block, Case, Example, Failure,
};

/// A deadline a failing probe never nears, even in a slow build.
const PATIENT: Deadline = Deadline(Duration::from_secs(30));

/// A deadline a stalled probe outruns.
const SHORT: Deadline = Deadline(Duration::from_millis(100));

impl Kind {
    /// Probes a fleet of this kind against servers that all fail or stall.
    async fn probe(
        self,
        stall: Option<Duration>,
    ) -> Result<FleetAnswer, Failure> {
        let case = Case::open()?;
        let body = Example::list("runners", &[Example::runner(1, "box")], 1);
        for path in [case.repo(REPO_RUNNERS), case.org(GROUPS)] {
            match stall {
                Some(wait) => {
                    let get = httpmock::Method::GET;
                    case.serve_slowly(get, &path, wait, body.clone()).await;
                }
                None => {
                    case.refuse(httpmock::Method::GET, &path, 500).await;
                }
            }
        }
        let plan = Plan {
            kind: self,
            token: None,
        };
        let deadline = stall.map_or(PATIENT, |_| SHORT);
        let github = case.github(support::TOKEN)?;
        let mut answers =
            github.probe_fleets([(0, plan.fleet())], deadline).await;
        Ok(answers.remove(&0).unwrap_or(FleetAnswer::Failed))
    }
}

/// How many cases the property below runs.
static FAILURES: Budget = Budget::of(Cases::PLENTY);

#[tokio::test(flavor = "multi_thread")]
async fn a_fleet_that_fails_is_none_free_not_an_error() {
    check!().with_type::<Kind>().for_each(|kind| {
        if !FAILURES.spend() {
            return Ok(());
        }
        let answer = Block::on(kind.probe(None))?;
        assert_eq!(answer, FleetAnswer::Failed);
        Ok::<_, Failure>(())
    });
}

#[tokio::test(flavor = "multi_thread")]
async fn a_fleet_that_outruns_its_deadline_is_timed_out() {
    check!().with_type::<Kind>().exhaustive().for_each(|kind| {
        let stall = Some(Duration::from_secs(2));
        let answer = Block::on(kind.probe(stall))?;
        assert_eq!(answer, FleetAnswer::TimedOut);
        Ok::<_, Failure>(())
    });
}
