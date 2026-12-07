//! The conversion from a prepared request into the Datalog program's input
//! facts.

mod tag_pool_facts;

use super::PlanRules;
use crate::request::cache::CacheState;
use crate::request::prepared::PreparedRequest;
use crate::tasks::input::{
    AffectedScope, CachePolicy, ListingStatus, ScriptPresence,
};
use crate::tasks::weight::RuleIndex;

impl From<&PreparedRequest<'_>> for PlanRules {
    /// Builds the program's starting facts from a prepared request.
    fn from(prepared: &PreparedRequest<'_>) -> Self {
        Self::default()
            .with_tasks(prepared)
            .with_selection(prepared)
            .with_weights(prepared)
            .with_tags(prepared)
            .with_pools(prepared)
    }
}

impl PlanRules {
    /// Adds facts for the tasks, their dependencies, their packages and their
    /// names.
    fn with_tasks(self, prepared: &PreparedRequest<'_>) -> Self {
        let tasks = || prepared.tasks.iter().enumerate();
        Self {
            all_tasks: prepared.list_positions_where(|_| true),
            scripted_task: prepared.list_positions_where(|task| {
                task.script == ScriptPresence::Present
            }),
            task_dep: tasks()
                .flat_map(|(at, (_, task))| {
                    task.deps.iter().map(move |dep| (at, dep.0))
                })
                .collect(),
            task_package: tasks()
                .map(|(at, (id, _))| (at, id.package.clone()))
                .collect(),
            task_name: tasks()
                .map(|(at, (id, _))| (at, id.task.clone()))
                .collect(),
            ..self
        }
    }

    /// Adds the facts that selection and the defer split judge each task by.
    fn with_selection(self, prepared: &PreparedRequest<'_>) -> Self {
        let request = prepared.request;
        let tasks = prepared.tasks.iter().enumerate();
        let other = request.defer_to.iter().flat_map(|other| &other.runs);
        Self {
            listed_task: prepared.list_positions_where(|task| {
                task.listing == ListingStatus::Listed
            }),
            uncached_task: prepared.list_positions_where(|task| {
                task.cacheable == CachePolicy::Uncached
            }),
            affected_task: prepared.list_positions_where(|task| {
                task.scope == AffectedScope::Affected
            }),
            cache_hit: prepared.list_positions_where(|task| {
                prepared.resolve_cache_state(task) == CacheState::Hit
            }),
            cache_force: vec![(request.force,)],
            run_is: vec![(request.selection.run,)],
            uncacheable_is: vec![(request.selection.uncacheable,)],
            hashed_task: tasks
                .filter_map(|(at, (id, task))| {
                    Some((at, (*id).clone(), task.hash.clone()?))
                })
                .collect(),
            deferred_to: other
                .map(|(id, hash)| (id.clone(), hash.clone()))
                .collect(),
            ..self
        }
    }

    /// Adds the recorded durations, the fallback rules that match each task and
    /// the default weight.
    fn with_weights(self, prepared: &PreparedRequest<'_>) -> Self {
        let request = prepared.request;
        let tasks = || prepared.tasks.iter().enumerate();
        let rules = || request.weights.fallback.iter().zip(0u16..);
        Self {
            recorded_duration: tasks()
                .filter_map(|(at, (id, _))| {
                    Some((at, request.durations.get(id)?.clone()))
                })
                .collect(),
            rule_match: tasks()
                .flat_map(|(at, (id, task))| {
                    let hits =
                        rules().filter(|(rule, _)| rule.matches_task(id, task));
                    hits.map(move |(_, rule)| (at, RuleIndex(rule)))
                })
                .collect(),
            fallback_rule: rules()
                .map(|(rule, at)| (RuleIndex(at), rule.seconds))
                .collect(),
            default_weight: vec![(request.weights.default_seconds,)],
            ..self
        }
    }
}
