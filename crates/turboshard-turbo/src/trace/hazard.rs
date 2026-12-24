//! The hazards that make a trace unfit to upload, and a trace with its
//! hazards.

use bolero_generator::TypeGenerator;
use serde::{Deserialize, Serialize};
use turboshard_plan::TaskHash;

use super::format::Trace;
use super::key::{TaskBasis, WeakKey};

/// # Trace Hazard
///
/// A reason that a trace cannot be trusted to stand for what the task reads.
/// A trace with any hazard is not uploaded.
#[derive(
    Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TypeGenerator,
)]
pub enum Hazard {
    /// The task's command failed.
    TaskFailed,
    /// The task ran more than once in the run.
    TaskRetried,
    /// A file or directory the task read changed between its first sight and
    /// the end of the task; the path is repository-relative.
    InputChanged(String),
    /// The task read git's history, such as an object or a branch, which every
    /// commit changes.
    ReadHistory,
    /// The task opened a path git tracks for writing; the path is
    /// repository-relative.
    WroteTracked(String),
    /// The task looked through a link that is not what the lockfile installs;
    /// the path is repository-relative.
    UnansweredLink(String),
    /// The task read a file or listed a directory outside the repository that
    /// is neither the system's nor a tool's own state, so no commit can vouch
    /// for it; the absolute path, cut to its first components.
    ReadOutside(String),
    /// A call or program ran where the recorder could not see it, so the
    /// trace may miss an input.
    Incomplete,
    /// Turbo recorded no definition hash, so no weak key exists.
    Unkeyed,
}

/// How many hazards a description spells out.
const DESCRIBED_HAZARDS: usize = 8;

/// # Recorded Trace
///
/// A trace with the hazards found while recording it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordedTrace {
    /// The trace.
    pub trace: Trace,
    /// The hazards; empty when the trace is fit to upload.
    pub hazards: Vec<Hazard>,
}

impl RecordedTrace {
    /// # Trace Is Uploadable
    ///
    /// Whether the trace has no hazard.
    #[must_use]
    pub fn is_uploadable(&self) -> bool {
        self.hazards.is_empty()
    }

    /// # Describe Hazards
    ///
    /// Words the first hazards and counts the rest.
    #[must_use]
    pub fn describe_hazards(&self) -> String {
        let rest = self.hazards.len().saturating_sub(DESCRIBED_HAZARDS);
        self.hazards
            .iter()
            .take(DESCRIBED_HAZARDS)
            .map(|hazard| format!("{hazard:?}"))
            .chain((rest > 0).then(|| format!("{rest} more")))
            .collect::<Vec<_>>()
            .join(", ")
    }

    /// Adds the retry hazard when the task's command spawned more than once.
    pub(super) fn mark_retries(mut self, spawns: usize) -> Self {
        if spawns > 1 {
            self.hazards.push(Hazard::TaskRetried);
        }
        self
    }

    /// # Complete Trace Identity
    ///
    /// Adds what turbo's hashing says of the task: its hash, and from its
    /// definition the weak and the portable key. A task with no definition hash
    /// is marked unkeyed, which makes it not uploadable.
    #[must_use]
    pub fn complete_identity(
        mut self,
        task_hash: Option<TaskHash>,
        basis: Option<&TaskBasis>,
    ) -> Self {
        self.trace.identity.task_hash = task_hash;
        self.trace.identity.weak_key = basis.map(WeakKey::derive_weak_key);
        self.trace.identity.portable_key =
            basis.map(WeakKey::derive_portable_key);
        if basis.is_none() {
            self.hazards.push(Hazard::Unkeyed);
        }
        self
    }
}

#[cfg(test)]
mod hazard_tests;
