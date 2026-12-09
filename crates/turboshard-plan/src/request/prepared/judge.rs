//! The verdict that selection gives a task if the task is planned.

use super::PreparedRequest;
use crate::request::cache::CacheForce;
use crate::rules::select::SelectRun;
use crate::tasks::input::{CachePolicy, TurboTask};
use crate::tasks::selected::TaskVerdict;

impl PreparedRequest<'_> {
    /// Returns the verdict that a planned task gets, from the force setting,
    /// the selection settings and what is known about the task.
    pub(crate) fn judge_task(&self, task: &TurboTask) -> TaskVerdict {
        let request = self.request;
        match (request.force, request.selection.run, task.cacheable) {
            (CacheForce::On, _, _) => TaskVerdict::Forced,
            (CacheForce::Off, SelectRun::All, _) => TaskVerdict::Everything,
            (CacheForce::Off, _, CachePolicy::Uncached) => {
                request.selection.uncacheable.judge_uncached(task.scope)
            }
            (CacheForce::Off, SelectRun::Affected, CachePolicy::Cached) => {
                TaskVerdict::from(task.scope)
            }
            (CacheForce::Off, SelectRun::Misses, CachePolicy::Cached) => {
                TaskVerdict::from(self.resolve_cache_state(task))
            }
        }
    }
}
