//! A setup's result, as other setups and tasks wait for it.

use tokio::sync::watch;
use turboshard_plan::CapName;

use super::scope::Effects;
use crate::readiness::{Exports, SetupFailed, SetupReason};

/// What a setup settled on: nothing yet, or its exports or failure.
pub(super) type Settled = Option<Result<Exports, SetupFailed>>;

/// A setup's result as other setups and tasks see it.
#[derive(Clone)]
pub(super) struct Ready(watch::Receiver<Settled>);

impl Ready {
    /// Where a setup sends its result, and where others read it.
    pub(super) fn channel() -> (watch::Sender<Settled>, Self) {
        let (tx, rx) = watch::channel(None);
        (tx, Self(rx))
    }

    /// Waits until the setup has settled, or its task is gone.
    pub(super) async fn done(&self) {
        let mut rx = self.0.clone();
        rx.wait_for(Option::is_some).await.ok();
    }

    /// One capability's exports, once it is ready.
    pub(super) async fn settle(
        self,
        cap: CapName,
    ) -> Result<Exports, SetupFailed> {
        let mut rx = self.0;
        let settled: Settled = match rx.wait_for(Option::is_some).await {
            Ok(settled) => settled.clone(),
            Err(_) => None,
        };
        settled.unwrap_or_else(|| {
            Err(SetupFailed {
                capability: cap,
                reason: SetupReason::from(
                    "the setup stopped without finishing",
                ),
            })
        })
    }
}

impl From<Effects> for Exports {
    fn from(effects: Effects) -> Self {
        Self {
            env: effects.env,
            path: effects.path,
        }
    }
}
