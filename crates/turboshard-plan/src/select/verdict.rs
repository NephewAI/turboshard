//! Why a planned task stays or goes.

use crate::cache::CacheState;
use crate::selection::{SelectRun, UncacheableRule};

/// Why a planned task stays or goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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

    /// The verdict of a run's `select.run` for a cacheable task.
    pub(super) fn from_run_rule(
        run: SelectRun,
        affected: bool,
        standing: CacheState,
    ) -> Self {
        match run {
            SelectRun::All => Self::Everything,
            SelectRun::Affected if affected => Self::Affected,
            SelectRun::Affected => Self::Unaffected,
            SelectRun::Misses if standing == CacheState::Hit => Self::Hit,
            SelectRun::Misses => Self::Missed,
        }
    }

    /// The `cache: false` rule.
    pub(super) fn from_uncached_rule(
        rule: UncacheableRule,
        affected: bool,
    ) -> Self {
        match (rule, affected) {
            (UncacheableRule::Never, _) => Self::NeverUncached,
            (UncacheableRule::Affected, false) => Self::Unaffected,
            (UncacheableRule::Affected, true)
            | (UncacheableRule::Always, _) => Self::Uncached,
        }
    }
}
