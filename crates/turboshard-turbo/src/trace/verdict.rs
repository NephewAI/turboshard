//! How far the judging of one missed task has come.

use std::collections::BTreeSet;

use sha2::{Digest as _, Sha256};
use turboshard_plan::TaskName;

use super::candidate_miss::CandidateMiss;
use super::changed_trace::ChangedTrace;
use super::format::Trace;
use super::miss::{MissKind, TraceMiss};
use super::stored::StoredTrace;

/// The SHA-256 of a trace's JSON text, which stands for the text when two
/// candidates of a task are compared.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct TraceDigest([u8; 32]);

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
    fn note_seen(&mut self, trace: &StoredTrace) -> bool {
        self.seen.insert(TraceDigest::of_text(trace.text.get()))
    }

    /// Adds the candidate `trace`, which does not hold because of `miss`.
    fn with_miss(self, trace: StoredTrace, miss: CandidateMiss) -> Self {
        let CandidateMiss { miss, changed } = miss;
        let changed = changed.map(|changed| ChangedTrace { trace, changed });
        let closest = self.closest.into_iter().chain(changed);
        Self {
            first_miss: self.first_miss.or(Some(miss)),
            closest: closest.reduce(ChangedTrace::pick_closest),
            seen: self.seen,
        }
    }
}

/// How far the judging of a missed task has come.
#[derive(Debug)]
pub(super) enum Judged {
    /// No candidate holds yet.
    Open(FailedCandidates),
    /// A candidate holds, which no later candidate replaces.
    Holds(StoredTrace),
}

impl Judged {
    /// A task none of whose candidates were judged.
    pub(super) fn start() -> Self {
        Self::Open(FailedCandidates::default())
    }

    /// Judges `trace` when the task still needs a candidate: a trace that was
    /// judged before is skipped, one that does not decode is a miss, and
    /// `check` says whether the decoded one holds.
    pub(super) fn judge_candidate(
        self,
        trace: StoredTrace,
        check: impl FnOnce(&Trace) -> Result<(), CandidateMiss>,
    ) -> Self {
        match self {
            Self::Holds(held) => Self::Holds(held),
            Self::Open(mut failed) => {
                if failed.note_seen(&trace) {
                    let decoded = Self::decode_candidate(&trace);
                    match decoded.and_then(|decoded| check(&decoded)) {
                        Ok(()) => Self::Holds(trace),
                        Err(miss) => Self::Open(failed.with_miss(trace, miss)),
                    }
                } else {
                    Self::Open(failed)
                }
            }
        }
    }

    /// Decodes a candidate, where text that is no trace is a miss.
    fn decode_candidate(trace: &StoredTrace) -> Result<Trace, CandidateMiss> {
        trace.decode_stored().map_err(|error| {
            tracing::debug!("a stored trace is undecodable: {error}");
            let reason = error.to_string();
            TraceMiss::about(MissKind::Undecodable, &reason).into()
        })
    }

    /// Gives the trace of `task` that holds, or the miss that is reported: the
    /// first candidate's, or one about the task's name when there was none.
    pub(super) fn into_verdict(
        self,
        task: &TaskName,
    ) -> Result<StoredTrace, FailedVerdict> {
        match self {
            Self::Holds(trace) => Ok(trace),
            Self::Open(failed) => Err(FailedVerdict {
                miss: failed.first_miss.unwrap_or_else(|| {
                    TraceMiss::about(MissKind::NoCandidate, &task.0)
                }),
                closest: failed.closest,
            }),
        }
    }

    /// Whether a candidate holds.
    pub(super) const fn is_settled(&self) -> bool {
        matches!(self, Self::Holds(_))
    }
}
