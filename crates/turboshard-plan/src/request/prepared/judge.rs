//! The verdict that selection gives a task if the task is planned.

use super::PreparedRequest;
use crate::request::cache::{CacheForce, CacheState};
use crate::rules::select::{SelectRun, UncacheableRule};
use crate::tasks::input::{AffectedScope, CachePolicy, TurboTask};
use crate::tasks::selected::TaskVerdict;

impl PreparedRequest<'_> {
    /// Returns the verdict that a planned task gets, from the force setting,
    /// the selection settings and what is known about the task.
    pub(crate) fn judge_task(&self, task: &TurboTask) -> TaskVerdict {
        let request = self.request;
        let affected = task.scope == AffectedScope::Affected;
        let uncached = task.cacheable == CachePolicy::Uncached;
        let by_scope = if affected {
            TaskVerdict::Affected
        } else {
            TaskVerdict::Unaffected
        };
        let by_cache = if self.resolve_cache_state(task) == CacheState::Hit {
            TaskVerdict::Hit
        } else {
            TaskVerdict::Missed
        };
        match (request.force, request.selection.run, uncached) {
            (CacheForce::On, _, _) => TaskVerdict::Forced,
            (CacheForce::Off, SelectRun::All, _) => TaskVerdict::Everything,
            (CacheForce::Off, _, true) => match request.selection.uncacheable {
                UncacheableRule::Never => TaskVerdict::NeverUncached,
                UncacheableRule::Always => TaskVerdict::Uncached,
                UncacheableRule::Affected if affected => TaskVerdict::Uncached,
                UncacheableRule::Affected => TaskVerdict::Unaffected,
            },
            (CacheForce::Off, SelectRun::Affected, false) => by_scope,
            (CacheForce::Off, SelectRun::Misses, false) => by_cache,
        }
    }
}
