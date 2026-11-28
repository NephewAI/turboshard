//! A call that outruns its deadline is timed out.

use std::time::Duration;

use bolero::check;
use bolero_generator::TypeGenerator;
use httpmock::Method;

use super::support::{self, Block, Case, Failure};
use crate::actions::api::{Deadline, GitHubError, GitRef, RunId};

/// A call that takes a deadline.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum Call {
    /// Reading a run.
    Read,
    /// Cancelling a run.
    Cancel,
    /// Downloading a zipball.
    Zipball,
}

impl Call {
    /// Calls a server that stalls, with a deadline it outruns.
    async fn check(self) -> Result<(), Failure> {
        let case = Case::open()?;
        let stall = Duration::from_secs(2);
        let deadline = Deadline(Duration::from_millis(100));
        let (method, path) = match self {
            Self::Read => (Method::GET, case.repo("/actions/runs/1")),
            Self::Cancel => (Method::POST, case.repo("/actions/runs/1/cancel")),
            Self::Zipball => (Method::GET, case.repo("/zipball/abc")),
        };
        case.serve_slowly(method, &path, stall, WORKFLOW_RUN).await;
        let github = case.github(support::TOKEN)?;
        let at = GitRef("abc".to_owned());
        let failed = match self {
            Self::Read => github.workflow_run(RunId(1), deadline).await.err(),
            Self::Cancel => github.cancel_run(RunId(1), deadline).await.err(),
            Self::Zipball => {
                github.zipball(&case.slug(), &at, deadline).await.err()
            }
        };
        let late = GitHubError::TimedOut(deadline);
        let failed = failed.map(|error| error.to_string());
        assert_eq!(failed, Some(late.to_string()));
        Ok(())
    }
}

/// An example body, as the stalled server answers.
const WORKFLOW_RUN: &str = support::WORKFLOW_RUN;

#[tokio::test(flavor = "multi_thread")]
async fn a_call_that_outruns_its_deadline_is_timed_out() {
    check!()
        .with_type::<Call>()
        .exhaustive()
        .for_each(|call| Block::on(call.check()));
}
