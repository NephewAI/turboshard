//! Units: tasks that must share a shard.

use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use serde::Serialize;
use serde_with::{DurationMilliSeconds, serde_as};

use crate::names::{CapName, PoolName};
use crate::request::prepared::PreparedRequest;
use crate::rules::datalog::{PlanRules, group_pairs};
use crate::tasks::input::TaskKey;

/// A unit's position in the plan.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize,
)]
#[serde(transparent)]
pub struct UnitIndex(pub usize);

/// Tasks that share a shard, with what they ask of it.
#[serde_as]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct ShardUnit {
    /// The tasks, sorted by id.
    pub tasks: Vec<TaskKey>,
    /// Their planned time, each missed prerequisite counted once.
    #[serde_as(as = "DurationMilliSeconds")]
    pub duration: Duration,
    /// Host capabilities the unit needs.
    pub host: BTreeSet<CapName>,
    /// Setup capabilities it needs.
    pub setup: BTreeSet<CapName>,
    /// Pools its tasks are pinned to.
    pub pins: BTreeSet<PoolName>,
    /// Positions of every scripted task that runs for the unit.
    #[serde(skip)]
    pub(crate) runs: BTreeSet<usize>,
    /// Pools every member may run on, as positions.
    #[serde(skip)]
    pub(crate) eligible: BTreeSet<usize>,
}

/// What the program concluded about each unit, by the unit's first task.
struct UnitFacts {
    /// Each unit's tasks.
    tasks: BTreeMap<usize, BTreeSet<usize>>,
    /// Each unit's running tasks.
    runs: BTreeMap<usize, BTreeSet<usize>>,
    /// Each unit's eligible pools.
    eligible: BTreeMap<usize, BTreeSet<usize>>,
    /// Each unit's pins.
    pins: BTreeMap<usize, BTreeSet<usize>>,
    /// Each unit's host needs.
    host: BTreeMap<usize, BTreeSet<CapName>>,
    /// Each unit's setup needs.
    setup: BTreeMap<usize, BTreeSet<CapName>>,
    /// Each unit's planned time.
    time: BTreeMap<usize, Duration>,
}

impl ShardUnit {
    /// The units of the given kept tasks, in the order of their first task.
    pub(crate) fn form_units(
        prepared: &PreparedRequest<'_>,
        rules: &PlanRules,
        kept: &[usize],
    ) -> Vec<Self> {
        let stay: BTreeSet<&usize> = kept.iter().collect();
        let roots = rules
            .unit_root
            .iter()
            .filter(|(task, _)| stay.contains(task));
        let facts = UnitFacts {
            tasks: group_pairs(roots.map(|(task, head)| (*head, *task))),
            runs: group_pairs(rules.unit_run.iter().copied()),
            eligible: group_pairs(rules.unit_eligible.iter().copied()),
            pins: group_pairs(rules.unit_pin.iter().copied()),
            host: group_pairs(rules.unit_host.iter().cloned()),
            setup: group_pairs(rules.unit_setup.iter().cloned()),
            time: rules.unit_ms.iter().copied().collect(),
        };
        let tasks = facts.tasks.iter();
        tasks
            .map(|(head, members)| facts.build_unit(prepared, *head, members))
            .collect()
    }
}

impl UnitFacts {
    /// The unit whose first task is `head`.
    fn build_unit(
        &self,
        prepared: &PreparedRequest<'_>,
        head: usize,
        members: &BTreeSet<usize>,
    ) -> ShardUnit {
        let pools = &prepared.request.pools;
        let pins = self.pins.get(&head).into_iter().flatten();
        let ids = members.iter().filter_map(|at| prepared.find_task_at(*at));
        ShardUnit {
            tasks: ids.map(|(id, _)| id.clone()).collect(),
            duration: self.time.get(&head).copied().unwrap_or_default(),
            host: self.host.get(&head).cloned().unwrap_or_default(),
            setup: self.setup.get(&head).cloned().unwrap_or_default(),
            pins: pins
                .filter_map(|pool| pools.get(*pool))
                .map(|pool| pool.name.clone())
                .collect(),
            runs: self.runs.get(&head).cloned().unwrap_or_default(),
            eligible: self.eligible.get(&head).cloned().unwrap_or_default(),
        }
    }
}
