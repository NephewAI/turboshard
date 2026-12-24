//! How far the judging of one missed task has come.

use turboshard_plan::TaskName;

use super::candidate_miss::CandidateMiss;
use super::failed_candidates::{FailedCandidates, FailedVerdict};
use super::format::Trace;
use super::miss::{MissKind, TraceMiss};
use super::stored::StoredTrace;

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

    /// Gives the trace of `task` that holds, or why none does.
    pub(super) fn into_verdict(
        self,
        task: &TaskName,
    ) -> Result<StoredTrace, FailedVerdict> {
        match self {
            Self::Holds(trace) => Ok(trace),
            Self::Open(failed) => Err(failed.into_verdict(task)),
        }
    }

    /// Whether a candidate holds.
    pub(super) const fn is_settled(&self) -> bool {
        matches!(self, Self::Holds(_))
    }
}
