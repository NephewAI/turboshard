//! The candidates of a missed task that do not hold.

use std::collections::BTreeSet;

use sha2::{Digest as _, Sha256};
use turboshard_plan::TaskName;

use super::candidate_miss::CandidateMiss;
use super::changed_trace::ChangedTrace;
use super::miss::{MissKind, TraceMiss};
use super::stored::StoredTrace;

/// The SHA-256 of a trace's JSON text, which stands for the text when two
/// candidates of a task are compared.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct TraceDigest([u8; 32]);

impl TraceDigest {
    /// Hashes `text`.
    fn of_text(text: &str) -> Self {
        Self(Sha256::digest(text).into())
    }
}

/// Why no candidate of a task holds.
#[derive(Debug)]
pub(super) struct FailedVerdict {
    /// The miss that is reported.
    pub(super) miss: TraceMiss,
    /// The candidate that the fewest changed paths keep from holding, if any.
    pub(super) closest: Option<ChangedTrace>,
}

/// What the judged candidates of a task show when none of them holds.
#[derive(Debug, Default)]
pub(super) struct FailedCandidates {
    /// Why the first candidate did not hold.
    first_miss: Option<TraceMiss>,
    /// The candidate that the fewest changed paths keep from holding, or
    /// `None` when something else keeps every one from it.
    closest: Option<ChangedTrace>,
    /// The candidates judged so far, which are not judged again.
    seen: BTreeSet<TraceDigest>,
}

impl FailedCandidates {
    /// Notes that `trace` is judged, and tells whether it was not before.
    pub(super) fn note_seen(&mut self, trace: &StoredTrace) -> bool {
        self.seen.insert(TraceDigest::of_text(trace.text.get()))
    }

    /// Adds the candidate `trace`, which does not hold because of `miss`.
    pub(super) fn with_miss(
        self,
        trace: StoredTrace,
        miss: CandidateMiss,
    ) -> Self {
        let CandidateMiss { miss, changed } = miss;
        let changed = changed.map(|changed| ChangedTrace { trace, changed });
        let closest = self.closest.into_iter().chain(changed);
        Self {
            first_miss: self.first_miss.or(Some(miss)),
            closest: closest.reduce(ChangedTrace::pick_closest),
            seen: self.seen,
        }
    }

    /// Gives the miss that is reported for `task`: the first candidate's, or
    /// one about the task's name when there was none.
    pub(super) fn into_verdict(self, task: &TaskName) -> FailedVerdict {
        let miss = self.first_miss.unwrap_or_else(|| {
            TraceMiss::about(MissKind::NoCandidate, &task.0)
        });
        FailedVerdict {
            miss,
            closest: self.closest,
        }
    }
}
