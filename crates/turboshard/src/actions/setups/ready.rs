//! A setup's result, as other setups and tasks wait for it.

use std::future::Future;

use futures::FutureExt;
use futures::future::{BoxFuture, Shared};
use tokio::task::AbortHandle;
use turboshard_plan::CapName;

use super::status::Timing;
use crate::readiness::{Exports, SetupFailed, SetupReason};

/// How a setup ended: when it ran, and its exports or failure.
#[derive(Clone)]
pub(super) struct Settled {
    /// When it ran; none when it never started.
    pub(super) timing: Option<Timing>,
    /// What it exported, or why it failed.
    pub(super) result: Result<Exports, SetupFailed>,
}

/// A setup running, which every clone waits on.
pub(super) type Capability = Shared<BoxFuture<'static, Settled>>;

impl Settled {
    /// What a task that was stopped before it finished left.
    fn from_stop(capability: CapName) -> Self {
        Self {
            timing: None,
            result: Err(SetupFailed {
                capability,
                reason: SetupReason::from(
                    "the setup stopped without finishing",
                ),
            }),
        }
    }

    /// Runs `task` on its own tokio task, giving what waits on it and stops it.
    pub(super) fn spawn_task(
        capability: CapName,
        task: impl Future<Output = Self> + Send + 'static,
    ) -> (Capability, AbortHandle) {
        let joined = tokio::spawn(task);
        let handle = joined.abort_handle();
        let waiting = async move {
            joined.await.unwrap_or_else(|_| Self::from_stop(capability))
        };
        (waiting.boxed().shared(), handle)
    }
}
