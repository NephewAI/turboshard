//! Cancelling the run when the config lists its event.

use std::time::Duration;

use turboshard_plan::Event;

use super::RunError;
use crate::actions::api::{CallDeadline, GitHubClient, RunId};
use crate::environment::ProcessEnvironment;
use turboshard_plan::RunId as RunNumber;

/// How long cancelling the run may take.
const LIMIT: Duration = Duration::from_secs(30);

/// A run that may be cancelled: its event is listed.
pub(super) struct RunCancellation<'a> {
    /// The run's environment.
    environment: &'a ProcessEnvironment,
    /// The run.
    run: RunNumber,
    /// The event it ran for.
    event: String,
}

impl<'a> RunCancellation<'a> {
    /// The cancel for a GitHub run whose event `listed` holds.
    pub(super) fn from_listed_event(
        environment: &'a ProcessEnvironment,
        listed: &[Event],
    ) -> Option<Self> {
        let run = &environment.run;
        let (event, id) = (run.event_name.clone()?, run.run_id?);
        let wanted = listed.iter().any(|each| each.to_string() == *event);
        wanted.then_some(Self {
            environment,
            run: id,
            event,
        })
    }

    /// Cancels the run and says so; a failure only warns.
    pub(super) async fn cancel_and_describe(self) -> Option<String> {
        match self.ask_github_to_cancel().await {
            Ok(()) => Some(format!(
                " · cancelling run {} ({})",
                self.run.0, self.event
            )),
            Err(error) => {
                tracing::warn!(%error, "couldn't cancel the run");
                None
            }
        }
    }

    /// Asks GitHub to cancel.
    async fn ask_github_to_cancel(&self) -> Result<(), RunError> {
        let github = GitHubClient::from_environment(self.environment)?;
        Ok(github
            .cancel_run(RunId(self.run.0), CallDeadline(LIMIT))
            .await?)
    }
}
