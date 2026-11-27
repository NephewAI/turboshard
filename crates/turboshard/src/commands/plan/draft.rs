//! The planner's request, from the graph, the cache's answers and the config.

use std::collections::{BTreeMap, BTreeSet};

use turboshard_plan::{
    CacheState, Overlays, PlanError, PlanRequest, Recorded, RunContext, RunId,
    TaskHash, TaskKey, Vars,
};

use super::evidence::Evidence;
use super::gather::Gathered;
use crate::commands::PlanInputs;
use crate::config::Selected;
use crate::environment::RunContext as Workflow;
use crate::turbo::cache::{Answers, Lookup};

/// Everything a request is made from.
pub(super) struct Draft<'a> {
    /// The command's inputs.
    pub(super) inputs: &'a PlanInputs,
    /// The config for the profile.
    pub(super) selected: &'a Selected,
    /// The run.
    pub(super) workflow: &'a Workflow,
    /// The graph, the recent plan and the free runners.
    pub(super) gathered: &'a Gathered,
    /// The cache's answers and the other run's plan.
    pub(super) evidence: Evidence,
}

impl Draft<'_> {
    /// The request, with each input where the planner reads it.
    pub(super) fn request(self) -> Result<PlanRequest, PlanError> {
        let run = RunContext::from(self.workflow);
        let vars = self.inputs.vars.0.clone();
        let overlays = self.overlays(&vars, &run)?;
        let selected = self.selected;
        Ok(PlanRequest {
            tasks: self.gathered.graph.graph.tasks.clone(),
            pools: selected.pools.clone(),
            capabilities: selected.capabilities.clone(),
            selection: selected.selection,
            weights: selected.weights.clone(),
            units: selected.units,
            env: selected.env.clone(),
            overlays,
            max: selected.max,
            cache: self.states(),
            durations: self.durations(),
            free: self.gathered.free.clone(),
            vars,
            run,
            force: self.inputs.force.into(),
            sample: self.inputs.sample.into(),
            defer_to: self.evidence.other,
            explain: self.inputs.explain.0.clone(),
        })
    }

    /// The overlays, with each `except` template filled in.
    fn overlays(
        &self,
        vars: &Vars,
        run: &RunContext,
    ) -> Result<Overlays, PlanError> {
        Ok(self.selected.overlays(vars, run)?)
    }

    /// Hit or miss for each hash the graph has.
    fn states(&self) -> BTreeMap<TaskHash, CacheState> {
        let graph = &self.gathered.graph.graph;
        let wanted: BTreeSet<&TaskHash> = graph.hashes().collect();
        let states = self.evidence.answers.states().into_iter();
        states.filter(|(hash, _)| wanted.contains(hash)).collect()
    }

    /// The cache's recorded duration for each task's hash in the recent plan.
    fn durations(&self) -> BTreeMap<TaskKey, Recorded> {
        let Some(recent) = &self.gathered.recent else {
            return BTreeMap::new();
        };
        let run = RunId(recent.run.run.0);
        let tasks = &self.gathered.graph.graph.tasks;
        let answers = &self.evidence.answers;
        let hashes = recent.plan.hashes.iter();
        let known = hashes.filter(|(task, _)| tasks.contains_key(*task));
        let recorded = |(task, hash): (&TaskKey, &TaskHash)| {
            let duration = Self::hit(answers, hash)?;
            let recorded = Recorded {
                duration,
                hash: hash.clone(),
                run,
            };
            Some((task.clone(), recorded))
        };
        known.filter_map(recorded).collect()
    }

    /// The duration a hit recorded, when it recorded one.
    fn hit(
        answers: &Answers,
        hash: &TaskHash,
    ) -> Option<turboshard_plan::Milliseconds> {
        match answers.0.get(hash)? {
            Lookup::Hit(duration) if duration.0 > 0 => Some(*duration),
            Lookup::Hit(_) | Lookup::Miss => None,
        }
    }
}
