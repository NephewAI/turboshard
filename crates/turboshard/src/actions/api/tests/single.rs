//! One run read and cancelled.

use bolero::check;
use bolero_generator::TypeGenerator;
use httpmock::Method;

use super::PATIENT;
use super::support::{self, Block, Case, Failure};
use crate::actions::api::{RunAttempt, RunId};

/// A call about one workflow run.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum Single {
    /// Reading the run.
    Read,
    /// Cancelling a run that is going.
    Cancel,
    /// Cancelling a run that has finished, or that a retry already cancelled.
    CancelFinished,
}

impl Single {
    /// The run the server knows.
    const RUN: RunId = RunId(30_433_642);

    /// Serves the run and its cancellation, which is a 409 for a finished run.
    async fn serve(self, case: &Case) {
        let status = if matches!(self, Self::CancelFinished) {
            409
        } else {
            202
        };
        let base = case.repo("/actions/runs/30433642");
        case.serve(&base, support::WORKFLOW_RUN).await;
        let cancel = format!("{base}/cancel");
        case.route(Method::POST, &cancel, |_, then| {
            then.status(status).body("{}");
        })
        .await;
    }

    /// Makes the call against a server answering as GitHub's examples do.
    async fn check(self) -> Result<(), Failure> {
        let case = Case::open()?;
        let github = case.github(support::TOKEN)?;
        let run = Self::RUN;
        self.serve(&case).await;
        match self {
            Self::Read => {
                let found = github.workflow_run(run, PATIENT).await?;
                assert_eq!((found.id, found.attempt), (run, RunAttempt(1)));
            }
            Self::Cancel | Self::CancelFinished => {
                github.cancel_run(run, PATIENT).await?;
            }
        }
        Ok(())
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn one_run_is_read_and_cancelled_even_when_already_cancelled() {
    check!()
        .with_type::<Single>()
        .for_each(|call| Block::on(call.check()));
}
