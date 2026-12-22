//! What became of the traces a shard offered to the cache.

use bolero_generator::TypeGenerator;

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
    /// Logs the counts, unless no trace was offered.
    pub(super) fn log_counts(self) -> Self {
        if self != Self::default() {
            tracing::info!(target: PHASE_TARGET, "{self}");
        }
        self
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
