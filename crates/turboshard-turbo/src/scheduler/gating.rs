//! The gate of a task: the setups it waits for and the pool of its batch.

use std::sync::Arc;

use futures::future::OptionFuture;
use turborepo_engine::{GateFailure, GateFuture};
use turboshard_plan::TaskKey;

use super::ram_gate::RamGate;
use super::shard::ShardScheduler;
use crate::batch::BatchPools;

impl ShardScheduler {
    /// Makes the future that waits for the setups that `key` needs, if it
    /// needs any, and records what they exported for it.
    pub(super) fn make_setup_gate(&self, key: &TaskKey) -> Option<GateFuture> {
        let wanted = self.needs.get().map(|needs| needs.get_needs(key))?;
        let wanted = Some(wanted).filter(|wanted| !wanted.is_empty())?;
        let waiting = self.readiness.wait_for_capabilities(&wanted);
        let exports = self.exports.clone();
        let key = key.clone();
        Some(Box::pin(async move {
            let ready = waiting
                .await
                .map_err(|failed| GateFailure(failed.to_string()))?;
            exports.insert_exports(key, ready);
            Ok(())
        }))
    }
}

/// Waits for the setups of `key`, then for its pool's batch to start when it
/// is a member. A failed setup notes the task as failed for the pools.
pub(super) async fn wait_for_gates(
    key: TaskKey,
    setup: Option<GateFuture>,
    pools: Option<Arc<BatchPools>>,
    ram: Option<Arc<RamGate>>,
    priority: f64,
) -> Result<(), GateFailure> {
    OptionFuture::from(setup)
        .await
        .unwrap_or(Ok(()))
        .inspect_err(|_| {
            pools
                .as_ref()
                .map(|pools| pools.note_failed(&key))
                .unwrap_or_default();
        })?;
    let joined = pools
        .and_then(|pools| pools.join_pool(&key, priority))
        .or_else(|| ram.map(|ram| ram.hold_task(key, priority)));
    OptionFuture::from(joined)
        .await
        .transpose()
        .map(|_| ())
        .map_err(|_| GateFailure(String::from("the batch pool closed")))
}
