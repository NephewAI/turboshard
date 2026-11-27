//! Cancelling the run when the config lists its event.

use std::time::Duration;

use turboshard_plan::Event;

use super::{Cancelling, Connection, RunError};
use crate::actions::api::{Deadline, RunId};
use crate::environment::{Environment, EventName, RunId as RunNumber};

/// How long cancelling the run may take.
const LIMIT: Duration = Duration::from_secs(30);

/// A run that may be cancelled: its event is listed.
pub(super) struct Cancel<'a> {
    /// The run's environment.
    environment: &'a Environment,
    /// The run.
    run: RunNumber,
    /// The event it ran for.
    event: EventName,
}

impl<'a> Cancel<'a> {
    /// The cancel for a GitHub run whose event `listed` holds.
    pub(super) fn of(
        environment: &'a Environment,
        listed: &[Event],
    ) -> Option<Self> {
        let run = &environment.run;
        let (event, id) = (run.event_name.clone()?, run.run_id?);
        let wanted =
            listed.iter().any(|each| each.to_string() == event.as_ref());
        (wanted && run.on_github()).then_some(Self {
            environment,
            run: id,
            event,
        })
    }

    /// Cancels the run; a failure only warns, since the tasks' failure stands.
    pub(super) async fn send(self) -> Option<Cancelling> {
        match self.ask().await {
            Ok(()) => Some(Cancelling {
                run: self.run,
                event: self.event,
            }),
            Err(error) => {
                tracing::warn!(%error, "couldn't cancel the run");
                None
            }
        }
    }

    /// Asks GitHub to cancel.
    async fn ask(&self) -> Result<(), RunError> {
        let github = Connection(self.environment).client()?;
        let github = github.ok_or(RunError::Missing {
            name: "github-token".into(),
        })?;
        let sent = github.cancel_run(RunId(self.run.0), Deadline(LIMIT));
        Ok(sent.await?)
    }
}
