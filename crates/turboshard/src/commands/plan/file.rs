//! The function that stores `plan.json`, the planner's plan, in the remote
//! cache.

use super::phase_timer::PhaseTimer;
use eyre::WrapErr as _;
use serde::Serialize;
use turboshard_turbo::RemoteCache;
use turboshard_turbo::RunKey;

/// Stores `plan` under `key` and waits for the uploads. The shard jobs read
/// their entries from it, so a failure fails the plan.
pub(super) async fn store_plan_in_cache<Plan: Serialize + Sync>(
    cache: &RemoteCache,
    key: &RunKey,
    plan: &Plan,
) -> eyre::Result<()> {
    let timer = PhaseTimer::new();
    cache
        .put_plan(key, plan)
        .await
        .wrap_err("couldn't store the plan in the cache")?;
    cache
        .finish_uploads()
        .await
        .wrap_err("couldn't finish the remote cache uploads of the plan")?;
    timer.log_phase("stored the plan");
    Ok(())
}
