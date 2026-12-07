//! What a pool fits and what a unit holds, read off a plan.

use std::collections::BTreeSet;

use crate::names::CapName;
use crate::request::plan::PlanRequest;
use crate::shards::plan::{PlannedTask, ShardPlan};

impl PlanRequest {
    /// Whether the pool at a position fits every task: hosts, refusals, pins.
    pub(in super::super) fn pool_fits(
        &self,
        at: usize,
        members: &[&PlannedTask],
    ) -> bool {
        let pool = self.pools.get(at);
        pool.is_some_and(|pool| {
            members.iter().all(|member| {
                let hosts = self.host_needs(member);
                let pins = self.pins_of(&member.id);
                hosts.iter().all(|need| pool.has.contains(need))
                    && member.needs.iter().all(|n| !pool.refuses.contains(n))
                    && pins.iter().all(|pin| self.pool_index(pin) == Some(at))
            })
        })
    }

    /// The host needs among a planned task's needs.
    pub(in super::super) fn host_needs(
        &self,
        task: &PlannedTask,
    ) -> BTreeSet<CapName> {
        task.needs
            .iter()
            .filter(|name| self.capabilities.is_host(name))
            .cloned()
            .collect()
    }
}

impl ShardPlan {
    /// The planned tasks of the unit a task is in.
    pub(in super::super) fn unit_members(
        &self,
        task: &PlannedTask,
    ) -> Vec<&PlannedTask> {
        let unit = self.units.get(task.unit.0).into_iter();
        let ids = unit.flat_map(|unit| &unit.tasks);
        ids.filter_map(|id| self.planned_tasks(id)).collect()
    }
}
