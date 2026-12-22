//! What turbo's hashing says of each task of the run, which keys its trace.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use turborepo_query_api::QueryRun as _;
use turborepo_run::Run;
use turboshard_plan::{TaskHash, TaskKey};

use crate::TurboError;
use crate::graph::{TurboParts, to_task_key};
use crate::trace::hazard::RecordedTrace;
use crate::trace::key::TaskBasis;

/// What turbo's hashing says of one task.
#[derive(Debug, Clone, Default)]
pub(super) struct TaskFingerprint {
    /// The task's hash.
    pub(super) hash: Option<TaskHash>,
    /// What the task runs, which its weak key comes from.
    pub(super) basis: Option<TaskBasis>,
}

impl TaskFingerprint {
    /// Keys the trace with the hash and the weak key.
    pub(super) fn complete_trace(
        self,
        recorded: RecordedTrace,
    ) -> RecordedTrace {
        recorded.complete_identity(self.hash, self.basis.as_ref())
    }
}

/// The fingerprint of each task, set once turbo's run is built.
#[derive(Debug, Default)]
pub(super) struct TaskFingerprints(
    pub(super) OnceLock<BTreeMap<TaskKey, TaskFingerprint>>,
);

impl TaskFingerprints {
    /// Hashes the tasks of `run`, as the plan does. Only the first call takes
    /// effect.
    pub(super) async fn record_hashes(
        &self,
        run: &Run,
    ) -> Result<(), TurboError> {
        let hashed = run.task_hashes().await?;
        let found = hashed.iter().map(|(id, task)| {
            let basis = task.parts.as_ref().map(|parts| TaskBasis {
                definition: TurboParts(parts).to_plan_parts().definition,
            });
            let hash = task.hash.clone().map(TaskHash::from);
            (to_task_key(id), TaskFingerprint { hash, basis })
        });
        self.0.set(found.collect()).ok();
        Ok(())
    }

    /// Finds the fingerprint of `task`; an empty one for a task never hashed.
    pub(super) fn find_fingerprint(&self, task: &TaskKey) -> TaskFingerprint {
        let found = self.0.get().and_then(|hashed| hashed.get(task));
        found.cloned().unwrap_or_default()
    }
}
