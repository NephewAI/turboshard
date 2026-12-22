//! What became of the traces a shard offered to the cache.

use bolero_generator::TypeGenerator;
use turboshard_turbo::RecordedTrace;

use crate::logging::PHASE_TARGET;

/// # Upload Tally
///
/// What became of the traces a shard offered to the cache.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct UploadTally {
    /// The traces the cache now holds.
    pub(crate) stored: usize,
    /// The traces with a hazard or no weak key, which stay out of the cache.
    pub(crate) held_back: usize,
    /// The traces the cache refused.
    pub(crate) failed: usize,
}

/// What became of one trace.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub(super) enum UploadOutcome {
    /// The cache holds it.
    Stored,
    /// It has a hazard, or no weak key.
    HeldBack,
    /// The cache refused it.
    Failed,
}

impl std::fmt::Display for UploadTally {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "traces: {} stored, {} held back, {} failed",
            self.stored, self.held_back, self.failed
        )
    }
}

impl UploadTally {
    /// Tallies a bundle that kept `kept` of the `traces` offered, and logs the
    /// traces that stayed out.
    pub(super) fn tally_bundle(traces: &[RecordedTrace], kept: usize) -> Self {
        traces
            .iter()
            .filter(|recorded| !recorded.is_uploadable())
            .for_each(|recorded| {
                let hazards = recorded.describe_hazards();
                tracing::info!(
                    target: PHASE_TARGET,
                    "trace of {} held back: {hazards}",
                    recorded.trace.identity.task,
                );
            });
        (0..traces.len()).fold(Self::default(), |tally, position| {
            tally.count(if position < kept {
                UploadOutcome::Stored
            } else {
                UploadOutcome::HeldBack
            })
        })
    }

    /// Counts one more trace with `outcome`.
    pub(super) const fn count(self, outcome: UploadOutcome) -> Self {
        match outcome {
            UploadOutcome::Stored => Self {
                stored: self.stored.saturating_add(1),
                ..self
            },
            UploadOutcome::HeldBack => Self {
                held_back: self.held_back.saturating_add(1),
                ..self
            },
            UploadOutcome::Failed => Self {
                failed: self.failed.saturating_add(1),
                ..self
            },
        }
    }

    /// Counts the stored traces as failed, for a cache that did not finish
    /// holding them.
    pub(super) const fn fail_stored(self) -> Self {
        Self {
            stored: 0,
            failed: self.stored.saturating_add(self.failed),
            ..self
        }
    }
}

#[cfg(test)]
mod tally_tests;
