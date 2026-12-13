//! The function that stores `plan.json`, the planner's plan, in the remote
//! cache.

use super::phase_timer::PhaseTimer;
use serde::Serialize;
use turboshard_turbo::RemoteCache;
use turboshard_turbo::RunKey;

/// Stores `plan` under `key` and waits for the uploads; a failure logs a
/// warning instead of failing the command.
pub(super) async fn store_plan_in_cache<Plan: Serialize + Sync>(
    cache: &RemoteCache,
    key: &RunKey,
    plan: &Plan,
) {
    let timer = PhaseTimer::new();
    let stored = cache.put_plan(key, plan).await;
    stored
        .inspect_err(|error| tracing::warn!(%error, "couldn't store plan.json"))
        .ok();
    let finished = cache.finish_uploads().await;
    finished
        .inspect_err(|error| {
            tracing::warn!(%error, "couldn't finish the remote cache uploads");
        })
        .ok();
    timer.log_phase("stored the plan");
}
