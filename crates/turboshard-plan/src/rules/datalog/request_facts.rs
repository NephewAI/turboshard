//! The conversion from a prepared request into the Datalog program's input
//! facts.

mod tag_pool_facts;

use super::PlanRules;
use crate::request::cache::{CacheForce, CacheState};
use crate::request::prepared::PreparedRequest;
use crate::rules::traces::TraceSkip;
use crate::tasks::input::{ListingStatus, ScriptPresence};
use crate::tasks::selected::TaskVerdict;

impl From<&PreparedRequest<'_>> for PlanRules {
    /// Builds the program's starting facts from a prepared request.
    fn from(prepared: &PreparedRequest<'_>) -> Self {
        Self::default()
            .with_tasks(prepared)
            .with_selection(prepared)
            .with_tags(prepared)
            .with_pools(prepared)
            .with_traces(prepared)
    }
}

impl PlanRules {
    /// Adds facts for the tasks, their dependencies, their packages and their
    /// weights.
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
            task_weight: tasks()
                .zip(&prepared.weights)
                .map(|((at, _), weight)| {
                    (at, weight.duration, weight.source.clone())
                })
                .collect(),
            ..self
        }
    }

    /// Adds the facts that say which missed tasks a recorded trace vouches
    /// for, and whether the run leaves them out.
    fn with_traces(self, prepared: &PreparedRequest<'_>) -> Self {
        let request = prepared.request;
        let tasks = || prepared.tasks.iter().enumerate();
        Self {
            trace_candidate: tasks()
                .filter(|(_, (id, task))| {
                    request.traces.mode.is_reading()
                        && request.traces.matched.contains(id)
                        && prepared.judge_task(task) == TaskVerdict::Missed
                })
                .map(|(at, _)| (at,))
                .collect(),
            trace_enforced: tasks()
                .filter(|_| request.traces.mode == TraceSkip::On)
                .map(|(at, _)| (at,))
                .collect(),
            ..self
        }
    }

    /// Adds the facts that selection and the defer split judge each task by.
    fn with_selection(self, prepared: &PreparedRequest<'_>) -> Self {
        let request = prepared.request;
        let tasks = || prepared.tasks.iter().enumerate();
        let other = request.defer_to.iter().flat_map(|other| &other.runs);
        Self {
            listed_task: prepared.list_positions_where(|task| {
                task.listing == ListingStatus::Listed
            }),
            missed_task: prepared.list_positions_where(|task| {
                request.force == CacheForce::On
                    || prepared.resolve_cache_state(task) != CacheState::Hit
            }),
            task_judgement: tasks()
                .map(|(at, (_, task))| (at, prepared.judge_task(task)))
                .collect(),
            hashed_task: tasks()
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
}
