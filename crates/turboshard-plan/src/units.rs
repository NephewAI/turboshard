//! Units: tasks that must share a shard.

use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;

use crate::names::{CapName, PoolName};
use crate::prepared::Prepared;
use crate::rules::{Answers, TaskIx};
use crate::task::{Script, TaskKey};
use crate::time::Milliseconds;

/// Tasks that share a shard, with what they ask of it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Unit {
    /// The tasks, sorted by id.
    pub tasks: Vec<TaskKey>,
    /// Their planned time, each missed prerequisite counted once.
    pub duration: Milliseconds,
    /// Host capabilities the unit needs.
    pub host: BTreeSet<CapName>,
    /// Setup capabilities it needs.
    pub setup: BTreeSet<CapName>,
    /// Pools its tasks are pinned to.
    pub pins: BTreeSet<PoolName>,
}

/// A unit with the positions the later steps work with.
pub(crate) struct UnitData {
    /// The unit as reported.
    pub(crate) unit: Unit,
    /// Positions of every scripted task that runs for the unit: members and prerequisites.
    pub(crate) runs: BTreeSet<usize>,
    /// Pools every member may run on, as positions.
    pub(crate) eligible: BTreeSet<usize>,
}

impl UnitData {
    /// Groups the kept tasks by their roots, in the order of each unit's first task.
    pub(crate) fn form(
        prepared: &Prepared<'_>,
        kept: &[usize],
        answers: &Answers,
    ) -> Vec<Self> {
        let mut groups: BTreeMap<TaskIx, Vec<usize>> = BTreeMap::new();
        for at in kept {
            let root = answers
                .roots
                .get(&TaskIx(*at))
                .copied()
                .unwrap_or(TaskIx(*at));
            groups.entry(root).or_default().push(*at);
        }
        let mut units: Vec<Self> = groups
            .into_values()
            .map(|members| Self::of(prepared, answers, members))
            .collect();
        units.sort_by(|a, b| a.unit.tasks.first().cmp(&b.unit.tasks.first()));
        units
    }

    /// One unit's facts, from its members.
    fn of(
        prepared: &Prepared<'_>,
        answers: &Answers,
        mut members: Vec<usize>,
    ) -> Self {
        members.sort_by_key(|at| prepared.graph.node(*at).map(|node| node.id));
        let mut gathered = Gathered::default();
        for at in &members {
            gathered.add(prepared, answers, *at);
        }
        let (host, setup) = prepared.split(&gathered.needs);
        let scripted = gathered
            .runs
            .iter()
            .filter_map(|at| prepared.graph.node(*at));
        let duration = scripted
            .filter(|node| node.task.script == Script::Present)
            .map(|node| node.weight.duration)
            .sum();
        let nodes = members.iter().filter_map(|at| prepared.graph.node(*at));
        let tasks = nodes.map(|node| node.id.clone()).collect();
        Self {
            unit: Unit {
                tasks,
                duration,
                host,
                setup,
                pins: gathered.pins,
            },
            runs: gathered.runs,
            eligible: gathered.eligible.unwrap_or_default(),
        }
    }
}

/// What a unit's members, taken together, run, need and may use.
#[derive(Default)]
struct Gathered {
    /// Positions of every scripted task that runs for the unit.
    runs: BTreeSet<usize>,
    /// Capabilities the members need.
    needs: BTreeSet<CapName>,
    /// Pools the members are pinned to.
    pins: BTreeSet<PoolName>,
    /// Pools every member so far may use.
    eligible: Option<BTreeSet<usize>>,
}

impl Gathered {
    /// Takes one member into account.
    fn add(&mut self, prepared: &Prepared<'_>, answers: &Answers, at: usize) {
        self.runs.insert(at);
        let reach = prepared.graph.reach(at);
        self.runs.extend(
            reach
                .into_iter()
                .filter(|dep| prepared.graph.scripted(*dep)),
        );
        let task = TaskIx(at);
        let needs = answers.needs.get(&task).into_iter().flatten();
        self.needs
            .extend(needs.filter_map(|cap| prepared.names.get(cap.0).cloned()));
        let pinned = answers.pinned.get(&task).into_iter().flatten();
        let pools =
            pinned.filter_map(|pool| prepared.request.pools.get(pool.0));
        self.pins.extend(pools.map(|pool| pool.name.clone()));
        let mine: BTreeSet<usize> = answers
            .eligible
            .get(&task)
            .into_iter()
            .flatten()
            .map(|pool| pool.0)
            .collect();
        self.eligible = Some(match self.eligible.take() {
            Some(so_far) => so_far.intersection(&mine).copied().collect(),
            None => mine,
        });
    }
}
