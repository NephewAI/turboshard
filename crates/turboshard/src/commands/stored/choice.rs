//! The choice of the cache that holds a run's plan.

use bolero_generator::TypeGenerator;
use thiserror::Error;
use turboshard_plan::PlanStore;

/// The run has no cache to store the plan in.
#[derive(Debug, Error, PartialEq, Eq)]
#[error(
    "no cache can hold the plan: the run has no turbo remote cache (set \
     TURBO_TOKEN and TURBO_TEAMID) and no GitHub Actions cache \
     (ACTIONS_RUNTIME_TOKEN and ACTIONS_RESULTS_URL, which only a JavaScript \
     action's step gets)"
)]
pub(crate) struct NoPlanStore;

/// # Available Plan Stores
///
/// Which caches a run can store its plan in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub(crate) struct AvailableStores {
    /// The run has a turbo remote cache.
    pub(crate) turbo: bool,
    /// The run has the GitHub Actions cache.
    pub(crate) actions: bool,
}

impl AvailableStores {
    /// Picks the turbo remote cache when there is one, then the Actions cache,
    /// and fails when there is neither.
    pub(crate) fn pick_plan_store(self) -> Result<PlanStore, NoPlanStore> {
        [
            (self.turbo, PlanStore::Turbo),
            (self.actions, PlanStore::Actions),
        ]
        .into_iter()
        .find_map(|(available, store)| available.then_some(store))
        .ok_or(NoPlanStore)
    }
}

#[cfg(test)]
mod choice_tests;
