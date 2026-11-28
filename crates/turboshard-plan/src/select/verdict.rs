//! Why a planned task stays or goes.

/// Why a planned task stays or goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TaskVerdict {
    /// Kept: it missed the cache.
    Missed,
    /// Kept: it is in the affected scope.
    Affected,
    /// Kept: the run takes everything.
    Everything,
    /// Kept: the run is forced.
    Forced,
    /// Kept: a `cache: false` task the rules keep.
    Uncached,
    /// Dropped: it hit the cache.
    Hit,
    /// Dropped: it isn't affected.
    Unaffected,
    /// Dropped: `uncacheable: never`.
    NeverUncached,
    /// Dropped: `sample` skipped it.
    SampledOut,
}

impl TaskVerdict {
    /// Whether the task stays.
    #[must_use]
    pub fn is_kept(self) -> bool {
        match self {
            Self::Missed
            | Self::Affected
            | Self::Everything
            | Self::Forced
            | Self::Uncached => true,
            Self::Hit
            | Self::Unaffected
            | Self::NeverUncached
            | Self::SampledOut => false,
        }
    }
}
