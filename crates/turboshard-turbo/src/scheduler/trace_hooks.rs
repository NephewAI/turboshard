//! The shard scheduler's tracing: the recorder it hands to turbo's spawn and
//! exit hooks.

use std::sync::Arc;

use turborepo_process::Command;
use turborepo_task_id::TaskId;
use turboshard_plan::TaskKey;

use super::shard::ShardScheduler;
use crate::trace::TraceRecorder;

impl ShardScheduler {
    /// # Trace Recorder
    ///
    /// Records the files that each task's process tree reads, with `recorder`;
    /// `None` traces nothing.
    #[must_use]
    pub fn with_trace_recorder(
        mut self,
        recorder: Option<Arc<TraceRecorder>>,
    ) -> Self {
        self.tracing = recorder;
        self
    }

    /// Waits for every trace to be sent on and ends the stream.
    pub(crate) async fn close_traces(&self) {
        if let Some(recorder) = &self.tracing {
            recorder.close_traces().await;
        }
    }

    /// Puts the task's command under the recorder's watch, unless a batch runs
    /// it.
    pub(super) fn watch_command(
        &self,
        task: &TaskId<'_>,
        command: &mut Command,
    ) {
        let key = TaskKey::from(task);
        let batched = self
            .batching
            .get()
            .is_some_and(|broker| broker.pools.is_member(&key));
        self.tracing
            .iter()
            .filter(|_| !batched)
            .for_each(|recorder| recorder.watch_task(&key, command));
    }

    /// Returns the recorder, when the run traces.
    pub(crate) fn trace_recorder(&self) -> Option<&Arc<TraceRecorder>> {
        self.tracing.as_ref()
    }

    /// Tells the recorder that the task ended.
    pub(super) fn finish_command(&self, task: &TaskId<'_>, succeeded: bool) {
        let key = TaskKey::from(task);
        self.tracing
            .iter()
            .for_each(|recorder| recorder.finish_task(&key, succeeded));
    }
}
