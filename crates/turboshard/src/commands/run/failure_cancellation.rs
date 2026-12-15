//! The cancellation of the run at the first failed task of a shard.

use std::io;
use std::sync::{Arc, OnceLock};
use std::time::Instant;

use turboshard_plan::{Event, TaskKey};
use turboshard_turbo::{FailureFuture, TaskFailureListener};

use super::RunLog;
use super::cancellation::{cancel_run, is_listed};
use crate::environment::ProcessEnvironment;

/// # Failure Cancellation
///
/// Cancels the workflow run the moment a task of the shard fails, and logs it.
/// Clones share whether a cancel was already requested.
#[derive(Debug, Clone)]
pub(super) struct FailureCancellation {
    /// The captured environment that names the run and holds the token.
    environment: ProcessEnvironment,
    /// The moment the shard run began, from which the failure time is read.
    began: Instant,
    /// Set once a cancel request was made, whatever GitHub answered.
    attempted: Arc<OnceLock<()>>,
}

impl FailureCancellation {
    /// Creates the cancellation for the run that `environment` names, timed
    /// from `began`.
    pub(super) fn new(
        environment: &ProcessEnvironment,
        began: Instant,
    ) -> Self {
        Self {
            environment: environment.clone(),
            began,
            attempted: Arc::default(),
        }
    }

    /// Gives the listener that cancels at the first failed task, or `None`
    /// when the run's event is not in `listed`.
    pub(super) fn listen_when_listed(
        &self,
        listed: &[Event],
    ) -> Option<Arc<dyn TaskFailureListener>> {
        let listener: Arc<dyn TaskFailureListener> = Arc::new(self.clone());
        is_listed(&self.environment, listed).then_some(listener)
    }

    /// Gives the moment the shard run began.
    pub(super) const fn start_time(&self) -> Instant {
        self.began
    }

    /// Tells whether a cancel request was already made.
    pub(super) fn has_attempted(&self) -> bool {
        self.attempted.get().is_some()
    }
}

impl TaskFailureListener for FailureCancellation {
    fn handle_task_failure(&self, task: &TaskKey) -> FailureFuture {
        let this = self.clone();
        let task = task.clone();
        Box::pin(async move {
            this.attempted.get_or_init(|| ());
            let cancelling = cancel_run(&this.environment).await;
            RunLog::new(io::stdout(), this.began)
                .write_task_failed_line(&task, cancelling.as_deref());
        })
    }
}
