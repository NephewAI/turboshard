//! The shard scheduler's tracing: the recorder it hands to turbo's spawn and
//! exit hooks, and the traces it gives back.

use std::sync::Arc;

use turborepo_process::Command;
use turborepo_task_id::TaskId;
use turboshard_plan::TaskKey;

use super::shard::ShardScheduler;
use crate::trace::{RecordedTrace, TraceRecorder};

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

    /// # Collect Task Traces
    ///
    /// Returns the traces that the recorder finished, which is none when the
    /// scheduler traces nothing.
    #[must_use]
    pub fn collect_traces(&self) -> Vec<RecordedTrace> {
        self.tracing
            .iter()
            .flat_map(|recorder| recorder.collect_traces())
            .collect()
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

    /// Tells the recorder that the task's command exited.
    pub(super) fn finish_command(&self, task: &TaskId<'_>, succeeded: bool) {
        let key = TaskKey::from(task);
        self.tracing
            .iter()
            .for_each(|recorder| recorder.finish_task(&key, succeeded));
    }
}
