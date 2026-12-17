//! Starts the recorder of a shard's traces.

use std::sync::Arc;

use super::ShardTurboRun;
use crate::trace::TraceRecorder;

impl ShardTurboRun<'_> {
    /// Starts the recorder the options ask for. When it cannot start, the run
    /// goes on untraced and says why once.
    pub(super) fn open_trace_recorder(&self) -> Option<Arc<TraceRecorder>> {
        self.options.tracing.clone().and_then(|settings| {
            TraceRecorder::open_recorder(self.root.as_std_path(), settings)
                .inspect_err(|error| tracing::warn!("{error}"))
                .ok()
        })
    }
}
