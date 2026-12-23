//! How far the judging of one missed task has come.

use std::collections::BTreeSet;

use sha2::{Digest as _, Sha256};
use turboshard_plan::TaskName;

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

/// How far the judging of a missed task has come.
#[derive(Debug)]
pub(super) enum Judged {
    /// No candidate holds yet.
    Open {
        /// Why the first candidate did not hold.
        first_miss: Option<TraceMiss>,
        /// The candidates judged so far, which are not judged again.
        seen: BTreeSet<TraceDigest>,
    },
    /// A candidate holds, which no later candidate replaces.
    Holds(StoredTrace),
}

impl Judged {
    /// A task none of whose candidates were judged.
    pub(super) const fn start() -> Self {
        Self::Open {
            first_miss: None,
            seen: BTreeSet::new(),
        }
    }

    /// Judges `trace` when the task still needs a candidate: a trace that was
    /// judged before is skipped, one that does not decode is a miss, and
    /// `check` says whether the decoded one holds.
    pub(super) fn judge_candidate(
        self,
        trace: StoredTrace,
        check: impl FnOnce(&Trace) -> Result<(), TraceMiss>,
    ) -> Self {
        match self {
            Self::Holds(held) => Self::Holds(held),
            Self::Open {
                first_miss,
                mut seen,
            } => {
                let verdict = seen
                    .insert(TraceDigest::of_text(trace.text.get()))
                    .then(|| {
                        trace.decode_stored().map_err(|error| {
                            tracing::debug!(
                                "a stored trace is undecodable: {error}"
                            );
                            let reason = error.to_string();
                            TraceMiss::about(MissKind::Undecodable, &reason)
                        })
                    })
                    .map(|decoded| decoded.and_then(|held| check(&held)));
                match verdict {
                    Some(Ok(())) => Self::Holds(trace),
                    Some(Err(miss)) => Self::Open {
                        first_miss: first_miss.or(Some(miss)),
                        seen,
                    },
                    None => Self::Open { first_miss, seen },
                }
            }
        }
    }

    /// Gives the trace of `task` that holds, or the miss that is reported: the
    /// first candidate's, or one about the task's name when there was none.
    pub(super) fn into_verdict(
        self,
        task: &TaskName,
    ) -> Result<StoredTrace, TraceMiss> {
        match self {
            Self::Holds(trace) => Ok(trace),
            Self::Open { first_miss, .. } => {
                Err(first_miss.unwrap_or_else(|| {
                    TraceMiss::about(MissKind::NoCandidate, &task.0)
                }))
            }
        }
    }

    /// Whether a candidate holds.
    pub(super) const fn is_settled(&self) -> bool {
        matches!(self, Self::Holds(_))
    }
}
