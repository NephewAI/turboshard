//! The program's input facts, read off a prepared request.

mod needs;

use super::PlanRules;
use crate::cache::CacheState;
use crate::prepared::PreparedRequest;
use crate::task::{AffectedScope, CachePolicy, ListingStatus, ScriptPresence};
use crate::weigh::RuleIndex;

impl PlanRules {
    /// The facts a prepared request starts the program from.
    pub(crate) fn from_request(prepared: &PreparedRequest<'_>) -> Self {
        Self::default()
            .with_tasks(prepared)
            .with_selection(prepared)
            .with_weights(prepared)
            .with_tags(prepared)
            .with_pools(prepared)
    }

    /// The tasks, their dependencies, packages and names.
    fn with_tasks(self, prepared: &PreparedRequest<'_>) -> Self {
        let tasks = || prepared.tasks.iter().enumerate();
        Self {
            task: prepared.positions_where(|_| true),
            scripted: prepared
                .positions_where(|task| task.script == ScriptPresence::Present),
            dep: tasks()
                .flat_map(|(at, (_, task))| {
                    let deps = task.deps.iter().map(|dep| dep.0);
                    deps.filter(move |dep| *dep != at).map(move |dep| (at, dep))
                })
                .collect(),
            package: tasks()
                .map(|(at, (id, _))| (at, id.package.clone()))
                .collect(),
            named: tasks().map(|(at, (id, _))| (at, id.task.clone())).collect(),
            ..self
        }
    }

    /// What selection and the defer split judge each task by.
    fn with_selection(self, prepared: &PreparedRequest<'_>) -> Self {
        let request = prepared.request;
        let tasks = prepared.tasks.iter().enumerate();
        let other = request.defer_to.iter().flat_map(|other| &other.runs);
        Self {
            listed: prepared
                .positions_where(|task| task.listing == ListingStatus::Listed),
            uncached: prepared.positions_where(|task| {
                task.cacheable == CachePolicy::Uncached
            }),
            affected: prepared
                .positions_where(|task| task.scope == AffectedScope::Affected),
            hit: prepared.positions_where(|task| {
                prepared.standing(task) == CacheState::Hit
            }),
            forced: vec![(request.force,)],
            run_is: vec![(request.selection.run,)],
            uncacheable_is: vec![(request.selection.uncacheable,)],
            hashed: tasks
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

    /// The recordings, the matching fallback rules and the default.
    fn with_weights(self, prepared: &PreparedRequest<'_>) -> Self {
        let request = prepared.request;
        let tasks = || prepared.tasks.iter().enumerate();
        let rules = || request.weights.fallback.iter().zip(0u16..);
        Self {
            recorded: tasks()
                .filter_map(|(at, (id, _))| {
                    Some((at, request.durations.get(*id)?.clone()))
                })
                .collect(),
            matches: tasks()
                .flat_map(|(at, (id, task))| {
                    let hits =
                        rules().filter(|(rule, _)| rule.matches_task(id, task));
                    hits.map(move |(_, rule)| (at, RuleIndex(rule)))
                })
                .collect(),
            fallback: rules()
                .map(|(rule, at)| (RuleIndex(at), rule.seconds.into()))
                .collect(),
            default_weight: vec![(request.weights.default_seconds.into(),)],
            ..self
        }
    }
}
