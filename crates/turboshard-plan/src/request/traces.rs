//! The trace matches a request carries: which tasks recorded traces vouch for.

use std::collections::BTreeSet;

use bolero_generator::{TypeGenerator, ValueGenerator, produce};

use crate::rules::traces::TraceSkip;
use crate::tasks::input::TaskKey;

/// # Trace Matches
///
/// The tasks whose recorded trace matches the current commit, and what the
/// plan does with them. The binary finds the matches from the stored traces;
/// the planner only decides which of them it may leave out.
///
/// # Examples
///
/// ```
/// use turboshard_plan::{TraceMatches, TraceSkip};
///
/// let matches = TraceMatches::default();
/// assert_eq!(matches.mode, TraceSkip::Off);
/// assert!(matches.matched.is_empty());
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq, TypeGenerator)]
pub struct TraceMatches {
    /// What the plan does with the matched tasks.
    #[generator(produce::<()>().map_gen(|()| TraceSkip::Off))]
    pub mode: TraceSkip,
    /// The tasks with a matching trace, which missed turbo's cache.
    #[generator(produce::<BTreeSet<_>>().with().len(0usize..=0))]
    pub matched: BTreeSet<TaskKey>,
}
