//! The read of a shard's full entry from the plan that the plan job stored.

use std::fmt;
use std::path::PathBuf;

use eyre::{WrapErr as _, eyre};
use turboshard_plan::{MatrixEntry, RoutedShard};
use turboshard_turbo::RunKey;

use super::StoredPlan;
use crate::environment::ProcessEnvironment;

/// The plan of one step in one run attempt, as the errors name it.
struct PlanOf(RunKey);

impl fmt::Display for PlanOf {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let RunKey {
            run, attempt, step, ..
        } = &self.0;
        write!(
            f,
            "run {} attempt {} step {} of job {}",
            run.0, attempt.0, step.action, step.job
        )
    }
}

impl ProcessEnvironment {
    /// # Read Shard Entry
    ///
    /// Reads the entry that a routed shard stands for from the plan of the run
    /// attempt that planned it, in the cache the shard names. It never guesses:
    /// a cache that cannot be reached, a plan that is missing and a plan
    /// without the shard each fail with the reason.
    pub(crate) async fn read_shard_entry(
        &self,
        shard: &RoutedShard,
        staging: PathBuf,
    ) -> eyre::Result<MatrixEntry> {
        let key = self.build_run_key_at(&shard.plan);
        let store = shard.plan.store;
        let cache =
            self.open_plan_cache(store, || Ok(self.connect_cache(staging)?))?;
        let read = cache.read_plan::<StoredPlan>(&key).await;
        let of = PlanOf(key);
        let plan = read
            .wrap_err_with(|| {
                format!("couldn't read the plan of {of} from {store}")
            })?
            .ok_or_else(|| {
                eyre!(
                    "couldn't find the plan of {of} in {store}; the plan job \
                     stores it before it writes the matrices, so the cache \
                     lost it or is not the one the plan job used"
                )
            })?;
        plan.find_entry(shard).cloned().ok_or_else(|| {
            eyre!("the plan of {of} in {store} has no shard `{}`", shard.name)
        })
    }
}
