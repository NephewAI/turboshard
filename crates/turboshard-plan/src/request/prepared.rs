//! The [`PreparedRequest`] type: a validated request that indexes its tasks by
//! position.

mod check;
mod judge;
mod weigh;

use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use crate::duration::sum_saturating;
use crate::error::PlanError;
use crate::names::CapName;
use crate::request::cache::CacheState;
use crate::request::plan::PlanRequest;
use crate::tasks::input::{CachePolicy, TaskKey, TurboTask};
use crate::tasks::tag::TaskTag;
use crate::tasks::weight::TaskWeight;

/// A request whose tags and templates passed validation, with its tasks indexed
/// by position.
pub(crate) struct PreparedRequest<'a> {
    /// The request being planned.
    pub(crate) request: &'a PlanRequest,
    /// The request's tasks, indexed by position in task-id order.
    pub(crate) tasks: &'a [(TaskKey, TurboTask)],
    /// The planned weight of each task, in task order.
    pub(crate) weights: Vec<TaskWeight>,
}

impl<'a> TryFrom<&'a PlanRequest> for PreparedRequest<'a> {
    type Error = PlanError;

    /// Indexes the tasks and checks every tag and template.
    fn try_from(request: &'a PlanRequest) -> Result<Self, Self::Error> {
        let mut prepared = Self {
            request,
            tasks: &request.tasks,
            weights: Vec::new(),
        };
        prepared.check_tags()?;
        prepared.check_variables()?;
        prepared.weights = prepared.weigh_tasks();
        Ok(prepared)
    }
}

impl<'a> PreparedRequest<'a> {
    /// Lists every task tag together with the position of the task that carries
    /// it.
    pub(crate) fn list_positioned_tags(&self) -> Vec<(usize, &'a TaskTag)> {
        let tasks = self.tasks.iter().enumerate();
        let tags = tasks.flat_map(|(at, (_, task))| {
            task.all_tags().map(move |tag| (at, tag))
        });
        tags.collect()
    }

    /// Groups the tasks at `positions` by the capabilities that their
    /// `before:` tags name.
    pub(crate) fn group_before_tags(
        &self,
        positions: &BTreeSet<usize>,
    ) -> BTreeMap<CapName, BTreeSet<TaskKey>> {
        let tasks = positions.iter().filter_map(|at| self.find_task_at(*at));
        let tags = tasks.flat_map(|(id, task)| {
            task.all_tags().filter_map(move |tag| match tag {
                TaskTag::Before(name) => Some((name.clone(), id.clone())),
                _ => None,
            })
        });
        tags.fold(BTreeMap::new(), |mut grouped, (name, id)| {
            grouped.entry(name).or_insert_with(BTreeSet::new).insert(id);
            grouped
        })
    }

    /// Sums the memory that the tasks at `positions` hold over their planned
    /// times, where one gigabyte held for a second counts as a second. It is
    /// zero when no task waits for memory.
    pub(crate) fn sum_ram_time(&self, positions: &BTreeSet<usize>) -> Duration {
        let ram = self.request.task_ram.as_ref();
        sum_saturating(positions.iter().filter_map(|at| {
            let (id, _) = self.find_task_at(*at)?;
            let need = u32::from(ram?.find_need(id).0.get());
            Some(self.weights.get(*at)?.duration.saturating_mul(need))
        }))
    }

    /// Returns the id and the task at a position, or `None` past the end.
    pub(crate) fn find_task_at(
        &self,
        at: usize,
    ) -> Option<(&'a TaskKey, &'a TurboTask)> {
        self.tasks.get(at).map(|(id, task)| (id, task))
    }

    /// Lists the positions of the tasks that pass a test, as one-column facts
    /// for the rules engine.
    pub(crate) fn list_positions_where(
        &self,
        test: impl Fn(&TurboTask) -> bool,
    ) -> Vec<(usize,)> {
        let tasks = self.tasks.iter().enumerate();
        let picked = tasks.filter(|(_, (_, task))| test(task));
        picked.map(|(at, _)| (at,)).collect()
    }

    /// Returns what the cache says about the task's hash; a task that is not
    /// cacheable never hits.
    pub(crate) fn resolve_cache_state(&self, task: &TurboTask) -> CacheState {
        let answer = task
            .hash
            .as_ref()
            .and_then(|hash| self.request.cache.get(hash).copied());
        match (task.cacheable, answer) {
            (CachePolicy::Cached, Some(CacheState::Hit)) => CacheState::Hit,
            (CachePolicy::Uncached, _)
            | (CachePolicy::Cached, Some(CacheState::Miss)) => CacheState::Miss,
            (CachePolicy::Cached, _) => CacheState::Unknown,
        }
    }
}
