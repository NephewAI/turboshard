//! Records the traces of a shard's tasks and stores them while the tasks run.

use futures::future::OptionFuture;
use tokio::sync::mpsc;
use turboshard_setups::RunningSetups;
use turboshard_turbo::{
    RecordedTrace, ShardOutcome, ShardSignals, ShardTracing, TraceSettings,
    TurboError,
};

use super::run::ShardRun;

impl ShardRun<'_> {
    /// Gives what the run traces when this run is one of the sampled ones, so
    /// that every shard of a sampled run records together; `None` otherwise.
    fn trace_settings(&self) -> Option<TraceSettings> {
        let run = &self.environment.guaranteed;
        self.traces.is_recording(run.run_id).then(|| TraceSettings {
            tasks: self.traces.tasks.clone(),
            run: run.run_id,
            attempt: run.run_attempt,
            shard: self.shard_entry().name.clone(),
            shim: self.environment.trace_shim(),
            scratch: self.workspace.temp.clone(),
            tool_cache: self.environment.runner.tool_cache.clone(),
        })
    }

    /// Runs the shard's tasks, and stores their traces as they arrive when
    /// the run records. The setups' holds close as soon as the tasks end.
    pub(super) async fn run_storing_traces(
        &self,
        setups: &RunningSetups,
        signals: &ShardSignals,
    ) -> Result<ShardOutcome, TurboError> {
        let (tracing, arriving) = self
            .trace_settings()
            .map(|settings| {
                let (finished, arriving) = mpsc::unbounded_channel();
                (ShardTracing { settings, finished }, arriving)
            })
            .unzip();
        let running = async {
            let ran = self.run_tasks(setups, signals, tracing).await;
            setups.close_waiting_holds();
            ran
        };
        let storing = OptionFuture::from(
            arriving.map(|arriving| self.store_traces(arriving)),
        );
        futures::future::join(running, storing).await.0
    }

    /// Stores the traces the shard records in the cache that holds the run's
    /// plan. Storing is best effort: a cache that fails is logged, and the
    /// shard's verdict does not change.
    async fn store_traces(
        &self,
        arriving: mpsc::UnboundedReceiver<RecordedTrace>,
    ) {
        let store = self.inputs.shard.0.plan.store;
        let staging = self.workspace.temp.clone();
        let opened = self
            .environment
            .open_trace_store(store, staging)
            .inspect_err(|error| {
                tracing::warn!("couldn't store the traces: {error:#}");
            });
        let run = &self.environment.guaranteed;
        let at = (run.run_id, run.run_attempt);
        let shard = &self.shard_entry().name;
        let limits = self.part_limits;
        if let Ok(opened) = opened {
            opened.upload_arriving(at, shard, limits, arriving).await;
        }
    }
}
