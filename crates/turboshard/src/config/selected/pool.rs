//! A pool's fleet probe, and the pool as the planner sees it.

use turboshard_plan::{EnvVar, FleetKind, Label, PoolName, RunnerReserve};

use crate::config::capacity::Probe;
use crate::config::model::Pool;

/// A fixed fleet to probe before planning.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FleetProbe {
    /// The pool.
    pub pool: PoolName,
    /// What to ask GitHub for.
    pub probe: Probe,
    /// Runners count only when they carry all of these.
    pub labels: Vec<Label>,
    /// The variable holding the probe's token; none uses `github-token`.
    pub token_env: Option<EnvVar>,
    /// Free runners to leave unclaimed.
    pub reserve: RunnerReserve,
}

impl Pool {
    /// The pool's fleet probe, if it has a capacity.
    pub(super) fn probe(&self, name: &PoolName) -> Option<FleetProbe> {
        let capacity = self.capacity.as_ref()?;
        Some(FleetProbe {
            pool: name.clone(),
            probe: capacity.probe.clone(),
            labels: capacity.labels.clone(),
            token_env: capacity.token_env.clone(),
            reserve: capacity.reserve,
        })
    }

    /// The pool as the planner sees it.
    pub(super) fn planned(
        &self,
        name: &PoolName,
    ) -> turboshard_plan::RunnerPool {
        turboshard_plan::RunnerPool {
            name: name.clone(),
            group: self.group.clone(),
            runs_on: self.runs_on.clone(),
            has: self.has.clone(),
            refuses: self.refuses.clone(),
            fleet: if self.capacity.is_some() {
                FleetKind::Fixed
            } else {
                FleetKind::Unlimited
            },
            on_full: self.on_full,
            priority: self.priority,
            cost: self.cost,
            shard: self.shard,
        }
    }
}
