//! What the stored traces say about the tasks that missed turbo's cache.

use std::collections::BTreeMap;

use turboshard_plan::{ReportCount, TaskKey};

use super::format::Trace;
use super::miss::MissKind;

/// # Trace Findings
///
/// What the stored traces say about the tasks that missed turbo's cache.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TraceFindings {
    /// The tasks whose trace holds, each with that trace.
    pub matched: BTreeMap<TaskKey, Trace>,
    /// Why each of the other missed tasks has no trace that holds.
    pub missed: BTreeMap<TaskKey, MissKind>,
    /// The traces of tasks that hit turbo's cache under the hash they were
    /// recorded at, which stay valid for the commit.
    pub refreshed: Vec<Trace>,
}

impl TraceFindings {
    /// # Count Misses
    ///
    /// Counts the missed tasks by the reason their traces do not hold.
    #[must_use]
    pub fn count_misses(&self) -> BTreeMap<MissKind, ReportCount> {
        self.missed
            .values()
            .fold(BTreeMap::new(), |mut counts, kind| {
                let count = counts.entry(*kind).or_insert(ReportCount(0));
                *count = ReportCount(count.0.saturating_add(1));
                counts
            })
    }

    /// # Count Considered Tasks
    ///
    /// Counts the missed tasks the findings judge.
    #[must_use]
    pub fn count_considered(&self) -> ReportCount {
        ReportCount::from(self.matched.len().saturating_add(self.missed.len()))
    }
}

impl TraceFindings {
    /// Adds a refreshed trace when there is one.
    pub(super) fn with_refreshed(mut self, trace: Option<Trace>) -> Self {
        self.refreshed.extend(trace);
        self
    }

    /// Records the verdict on a missed task: the trace that holds, or why none
    /// does.
    pub(super) fn with_verdict(
        mut self,
        key: &TaskKey,
        verdict: Result<Trace, MissKind>,
    ) -> Self {
        match verdict {
            Ok(trace) => self.matched.insert(key.clone(), trace).map(drop),
            Err(kind) => self.missed.insert(key.clone(), kind).map(drop),
        };
        self
    }
}
