//! The [`PreparedRequest`] type: a validated request that indexes its tasks by
//! position.

mod check;

use crate::error::PlanError;
use crate::request::cache::CacheState;
use crate::request::plan::PlanRequest;
use crate::tasks::input::{CachePolicy, TaskKey, TurboTask};
use crate::tasks::tag::TaskTag;

/// A request whose tags and templates passed validation, with its tasks indexed
/// by position.
pub(crate) struct PreparedRequest<'a> {
    /// The request being planned.
    pub(crate) request: &'a PlanRequest,
    /// The request's tasks, indexed by position in task-id order.
    pub(crate) tasks: &'a [(TaskKey, TurboTask)],
}

impl<'a> TryFrom<&'a PlanRequest> for PreparedRequest<'a> {
    type Error = PlanError;

    /// Indexes the tasks and checks every tag and template.
    fn try_from(request: &'a PlanRequest) -> Result<Self, Self::Error> {
        let prepared = Self {
            request,
            tasks: &request.tasks,
        };
        prepared.check_tags()?;
        prepared.check_variables()?;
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
