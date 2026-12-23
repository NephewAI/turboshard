//! The function that stores `plan.json`, the planner's plan, in the cache that
//! holds a run's plan.

use std::future::Future;

use super::phase_timer::PhaseTimer;
use crate::commands::stored::PlanCache;
use eyre::{WrapErr as _, ensure};
use serde::Serialize;
use turboshard_plan::PlanStore;
use turboshard_turbo::RunKey;

/// Queues `plan` under `key` in `cache`, awaits `alongside` to queue the
/// plan job's other writes, then waits until the uploads end. The shard jobs
/// read their entries from the plan, so the plan fails when the cache doesn't
/// hold it.
pub(super) async fn store_plan_in_cache<Plan: Serialize + Sync>(
    cache: &PlanCache,
    store: PlanStore,
    key: &RunKey,
    plan: &Plan,
    alongside: impl Future<Output = ()>,
) -> eyre::Result<()> {
    let timer = PhaseTimer::new();
    cache
        .put_plan(key, plan)
        .await
        .wrap_err_with(|| format!("couldn't store the plan in {store}"))?;
    alongside.await;
    cache
        .finish_uploads()
        .await
        .wrap_err_with(|| format!("couldn't store the plan in {store}"))?;
    ensure!(
        cache.has_stored_plan(key).await?,
        "{store} doesn't hold the plan after its upload, so no shard could \
         read it; run the plan job again"
    );
    timer.log_phase("stored the plan");
    Ok(())
}
