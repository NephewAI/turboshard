//! The [`ShardUnit`] type: tasks that must share a shard, with what they ask of
//! it.

use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use serde::Serialize;
use serde_with::{DurationMilliSeconds, serde_as};

use crate::duration::sum_saturating;
use crate::names::{CapName, PoolName};
use crate::request::prepared::PreparedRequest;
use crate::rules::datalog::{PlanRules, group_pairs};
use crate::tasks::input::TaskKey;

/// # Unit Index
///
/// The position of a unit in the plan's list of units.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize,
)]
#[serde(transparent)]
pub struct UnitIndex(pub usize);

/// # Shard Unit
///
/// A set of tasks that must share a shard, together with the capabilities and
/// pools that they need or are pinned to.
#[serde_as]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct ShardUnit {
    /// The tasks in the unit, sorted by id.
    pub tasks: Vec<TaskKey>,
    /// The unit's planned time, counting each missed prerequisite once.
    #[serde_as(as = "DurationMilliSeconds")]
    pub duration: Duration,
    /// The planned time of the longest task that runs for the unit.
    #[serde(skip)]
    pub(crate) longest: Duration,
    /// The memory that the unit's tasks hold over their planned times, where
    /// one gigabyte held for a second counts as a second.
    #[serde(skip)]
    pub(crate) ram_time: Duration,
    /// The host capabilities that the unit needs.
    pub host: BTreeSet<CapName>,
    /// The setup capabilities that the unit needs.
    pub setup: BTreeSet<CapName>,
    /// The setups that wait for the end of tasks that run for the unit, from
    /// their `before:` tags.
    #[serde(skip_serializing_if = "BTreeSet::is_empty")]
    pub delays: BTreeSet<CapName>,
    /// The pools that the unit's tasks are pinned to with `pool:` tags.
    pub pins: BTreeSet<PoolName>,
    /// The positions of every scripted task that runs for the unit.
    #[serde(skip)]
    pub(crate) runs: BTreeSet<usize>,
    /// The positions of the pools that every member may run on.
    #[serde(skip)]
    pub(crate) eligible: BTreeSet<usize>,
}

/// What the Datalog program concluded about each unit, keyed by the position of
/// the unit's first task.
struct UnitFacts {
    /// The tasks of each unit.
    tasks: BTreeMap<usize, BTreeSet<usize>>,
    /// The running tasks of each unit.
    runs: BTreeMap<usize, BTreeSet<usize>>,
    /// The eligible pools of each unit.
    eligible: BTreeMap<usize, BTreeSet<usize>>,
    /// The pins of each unit.
    pins: BTreeMap<usize, BTreeSet<usize>>,
    /// The host needs of each unit.
    host: BTreeMap<usize, BTreeSet<CapName>>,
    /// The setup needs of each unit.
    setup: BTreeMap<usize, BTreeSet<CapName>>,
}

impl ShardUnit {
    /// Builds the units of the given kept tasks, in the order of their first
    /// task.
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
        };
        let tasks = facts.tasks.iter();
        tasks
            .map(|(head, members)| facts.build_unit(prepared, *head, members))
            .collect()
    }
}

impl UnitFacts {
    /// Builds the unit whose first task is at position `head`.
    fn build_unit(
        &self,
        prepared: &PreparedRequest<'_>,
        head: usize,
        members: &BTreeSet<usize>,
    ) -> ShardUnit {
        let pools = &prepared.request.pools;
        let pins = self.pins.get(&head).into_iter().flatten();
        let ids = members.iter().filter_map(|at| prepared.find_task_at(*at));
        let runs = self.runs.get(&head).cloned().unwrap_or_default();
        let weights = runs.iter().filter_map(|at| prepared.weights.get(*at));
        let times = weights.map(|weight| weight.duration);
        let setups = self.setup.get(&head).into_iter().flatten();
        let caps = &prepared.request.capabilities;
        let before = caps.before_task_setups().map(|(name, _)| name.clone());
        ShardUnit {
            tasks: ids.map(|(id, _)| id.clone()).collect(),
            duration: sum_saturating(times.clone()),
            longest: times.max().unwrap_or_default(),
            ram_time: prepared.sum_ram_time(&runs),
            host: self.host.get(&head).cloned().unwrap_or_default(),
            setup: setups.cloned().chain(before).collect(),
            pins: pins
                .filter_map(|pool| pools.get(*pool))
                .map(|pool| pool.name.clone())
                .collect(),
            delays: prepared.group_before_tags(&runs).into_keys().collect(),
            runs,
            eligible: self.eligible.get(&head).cloned().unwrap_or_default(),
        }
    }
}
