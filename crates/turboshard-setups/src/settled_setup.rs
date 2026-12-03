//! A setup's result, as other setups and tasks wait for it.

use std::future::Future;

use futures::FutureExt;
use futures::future::{BoxFuture, Shared};
use tokio::task::AbortHandle;
use turboshard_plan::CapName;

use super::setup_timing::SetupTiming;
use crate::failed_setup_error::FailedSetupError;
use crate::setup_exports::SetupExports;

/// How a setup ended: when it ran, and its exports or failure.
#[derive(Clone)]
pub(super) struct SettledSetup {
    /// When it ran; none when it never started.
    pub(super) timing: Option<SetupTiming>,
    /// What it exported, or why it failed.
    pub(super) result: Result<SetupExports, FailedSetupError>,
}

/// A setup running, which every clone waits on.
pub(super) type SetupFuture = Shared<BoxFuture<'static, SettledSetup>>;

impl SettledSetup {
    /// What a task that was stopped before it finished left.
    fn from_stop(capability: CapName) -> Self {
        Self {
            timing: None,
            result: Err(FailedSetupError {
                capability,
                reason: String::from("the setup stopped without finishing"),
            }),
        }
    }

    /// Runs `task` on its own tokio task, giving what waits on it and stops it.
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
