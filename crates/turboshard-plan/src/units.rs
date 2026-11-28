//! Units: tasks that must share a shard.

use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;

use crate::names::{CapName, PoolName};
use crate::prepared::PreparedRequest;
use crate::rules::{RuleAnswers, TaskIx};
use crate::task::{ScriptPresence, TaskKey};
use crate::time::DurationMillis;

/// Tasks that share a shard, with what they ask of it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ShardUnit {
    /// The tasks, sorted by id.
    pub tasks: Vec<TaskKey>,
    /// Their planned time, each missed prerequisite counted once.
    pub duration: DurationMillis,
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

impl ShardUnit {
    /// Groups the kept tasks by root, in the order of each unit's first task.
    pub(crate) fn form_units(
        prepared: &PreparedRequest<'_>,
        kept: &[usize],
        answers: &RuleAnswers,
    ) -> Vec<Self> {
        let groups = kept.iter().fold(
            BTreeMap::<TaskIx, Vec<usize>>::new(),
            |mut groups, at| {
                let task = TaskIx(*at);
                let root = answers.roots.get(&task).copied().unwrap_or(task);
                groups.entry(root).or_default().push(*at);
                groups
            },
        );
        let mut units: Vec<Self> = groups
            .into_values()
            .map(|members| Self::from_members(prepared, answers, members))
            .collect();
        units.sort_by(|a, b| a.tasks.first().cmp(&b.tasks.first()));
        units
    }

    /// One unit's facts, from its members.
    fn from_members(
        prepared: &PreparedRequest<'_>,
        answers: &RuleAnswers,
        mut members: Vec<usize>,
    ) -> Self {
        members
            .sort_by_key(|at| prepared.graph.node_at(*at).map(|node| node.id));
        let gathered = members
            .iter()
            .fold(GatheredNeeds::default(), |gathered, at| {
                gathered.with_member(prepared, answers, *at)
            });
        let (host, setup) = prepared.split_needs(&gathered.needs);
        let scripted = gathered
            .runs
            .iter()
            .filter_map(|at| prepared.graph.node_at(*at));
        let duration = scripted
            .filter(|node| node.task.script == ScriptPresence::Present)
            .map(|node| node.weight.duration)
            .sum();
        let nodes = members.iter().filter_map(|at| prepared.graph.node_at(*at));
        let tasks = nodes.map(|node| node.id.clone()).collect();
        Self {
            tasks,
            duration,
            host,
            setup,
            pins: gathered.pins,
            runs: gathered.runs,
            eligible: gathered.eligible.unwrap_or_default(),
        }
    }
}

/// What a unit's members, taken together, run, need and may use.
#[derive(Default)]
struct GatheredNeeds {
    /// Positions of every scripted task that runs for the unit.
    runs: BTreeSet<usize>,
    /// Capabilities the members need.
    needs: BTreeSet<CapName>,
    /// Pools the members are pinned to.
    pins: BTreeSet<PoolName>,
    /// Pools every member so far may use.
    eligible: Option<BTreeSet<usize>>,
}

impl GatheredNeeds {
    /// Takes one member into account.
    fn with_member(
        mut self,
        prepared: &PreparedRequest<'_>,
        answers: &RuleAnswers,
        at: usize,
    ) -> Self {
        self.runs.insert(at);
        let reach = prepared.graph.missed_prerequisites(at);
        let scripted =
            reach.iter().filter(|dep| prepared.graph.is_scripted(**dep));
        self.runs.extend(scripted);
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
        self.eligible = Some(match self.eligible {
            Some(so_far) => so_far.intersection(&mine).copied().collect(),
            None => mine,
        });
        self
    }
}
