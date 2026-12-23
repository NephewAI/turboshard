//! This module holds the result of a setup as the other setups and tasks wait
//! for it.

use std::future::Future;
use std::time::Duration;

use futures::FutureExt;
use futures::future::{BoxFuture, Shared};
use tokio::task::AbortHandle;
use turboshard_plan::CapName;

use crate::error::{FailedSetupError, SetupError};
use crate::running::exports::SetupExports;
use crate::running::timing::{SetupTiming, SetupVerdict};

/// How a setup ended: when it ran, and its exports or its failure.
#[derive(Clone)]
pub(super) struct SettledSetup {
    /// When the setup ran, or `None` when it never started.
    pub(super) timing: Option<SetupTiming>,
    /// What the setup exported, or why it failed.
    pub(super) result: Result<SetupExports, FailedSetupError>,
}

/// A running setup, which every clone waits on.
pub(super) type SetupFuture = Shared<BoxFuture<'static, SettledSetup>>;

impl SettledSetup {
    /// Creates the result of a setup whose steps ran from `started` to
    /// `ended`, both measured from the start of the shard.
    pub(super) fn from_steps(
        capability: &CapName,
        (started, ended): (Duration, Duration),
        result: Result<SetupExports, SetupError>,
    ) -> Self {
        let verdict = result
            .as_ref()
            .map_or(SetupVerdict::Failed, |_| SetupVerdict::Ready);
        Self {
            timing: Some(SetupTiming {
                capability: capability.clone(),
                started,
                ended,
                verdict,
            }),
            result: result.map_err(|error| FailedSetupError {
                capability: capability.clone(),
                reason: error.to_string(),
            }),
        }
    }

    /// Creates the result of a task that was stopped before it finished.
    fn from_stop(capability: CapName) -> Self {
        Self {
            timing: None,
            result: Err(FailedSetupError {
                capability,
                reason: String::from("the setup stopped without finishing"),
            }),
        }
    }

    /// Runs `task` on its own tokio task and returns the future that waits on
    /// it with the handle that stops it.
    pub(super) fn spawn_task(
        capability: CapName,
        task: impl Future<Output = Self> + Send + 'static,
    ) -> (SetupFuture, AbortHandle) {
        let joined = tokio::spawn(task);
        let handle = joined.abort_handle();
        let waiting = async move {
            joined.await.unwrap_or_else(|_| Self::from_stop(capability))
        };
        (waiting.boxed().shared(), handle)
    }
}
