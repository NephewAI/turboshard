//! The function that stores `plan.json`, the planner's plan, in the cache that
//! holds a run's plan.

use super::phase_timer::PhaseTimer;
use crate::commands::stored::PlanCache;
use eyre::WrapErr as _;
use serde::Serialize;
use turboshard_plan::PlanStore;
use turboshard_turbo::RunKey;

/// Stores `plan` under `key` in `cache` and waits until the cache holds it.
/// The shard jobs read their entries from it, so a failure fails the plan.
pub(super) async fn store_plan_in_cache<Plan: Serialize + Sync>(
    cache: &PlanCache,
    store: PlanStore,
    key: &RunKey,
    plan: &Plan,
) -> eyre::Result<()> {
    let timer = PhaseTimer::new();
    cache
        .put_plan(key, plan)
        .await
        .wrap_err_with(|| format!("couldn't store the plan in {store}"))?;
    timer.log_phase("stored the plan");
    Ok(())
}
