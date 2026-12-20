//! The [`TaskVerdict`] type: why selection keeps or drops a planned task.

use crate::request::cache::CacheState;
use crate::tasks::input::AffectedScope;

/// # Selection Verdict
///
/// The reason why selection keeps or drops a planned task. The variants say
/// which rule decided.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TaskVerdict {
    /// Kept because the task missed the remote cache.
    Missed,
    /// Kept because the task is in the affected scope.
    Affected,
    /// Kept because the run takes every planned task.
    Everything,
    /// Kept because the run is forced past the cache.
    Forced,
    /// Kept because the task has `cache: false` and the `uncacheable` rule
    /// keeps it.
    Uncached,
    /// Dropped because the task hit the remote cache.
    Hit,
    /// Dropped because a recorded trace shows that none of its inputs changed.
    Traced,
    /// Dropped because the task is not in the affected scope.
    Unaffected,
    /// Dropped because the task has `cache: false` and `uncacheable` is
    /// `never`.
    NeverUncached,
}

impl From<AffectedScope> for TaskVerdict {
    /// Keeps a task in the affected scope and drops one outside it.
    fn from(scope: AffectedScope) -> Self {
        match scope {
            AffectedScope::Affected => Self::Affected,
            AffectedScope::Unaffected => Self::Unaffected,
        }
    }
}

impl From<CacheState> for TaskVerdict {
    /// Drops a task that hit the cache and keeps any other.
    fn from(state: CacheState) -> Self {
        match state {
            CacheState::Hit => Self::Hit,
            CacheState::Miss | CacheState::Unknown => Self::Missed,
        }
    }
}

impl TaskVerdict {
    /// # Task Kept Check
    ///
    /// Returns whether the verdict keeps the task in the plan.
    #[must_use]
    pub fn is_kept(self) -> bool {
        match self {
            Self::Missed
            | Self::Affected
            | Self::Everything
            | Self::Forced
            | Self::Uncached => true,
            Self::Hit
            | Self::Traced
            | Self::Unaffected
            | Self::NeverUncached => false,
        }
    }
}
