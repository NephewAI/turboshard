//! The [`TaskVerdict`] type: why selection keeps or drops a planned task.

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
    /// Dropped because the task is not in the affected scope.
    Unaffected,
    /// Dropped because the task has `cache: false` and `uncacheable` is
    /// `never`.
    NeverUncached,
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
            Self::Hit | Self::Unaffected | Self::NeverUncached => false,
        }
    }
}
