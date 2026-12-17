//! The keys that a stored trace goes under: the weak key that groups the
//! traces of the same command, and the key of one stored trace.

use bolero_generator::{TypeGenerator, produce};
use serde::{Deserialize, Serialize};
use turboshard_plan::{RunAttempt, RunId, TaskKey};

use crate::cache::hash::hash_parts;

/// The version of the recorder and the trace format, which a different
/// recorder's traces must not share a weak key with.
const RECORDER_VERSION: &str = "1";

/// # Task Command Basis
///
/// What decides whether two runs of a task execute the same thing: its command
/// or script text and its definition in `turbo.json`, both as the run summary
/// states them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskBasis {
    /// The task's command, such as the text of its package script.
    pub command: String,
    /// The task's resolved definition in `turbo.json`, as JSON text.
    pub definition: String,
}

/// # Weak Trace Key
///
/// Groups the traces of one task that ran the same command, under the same
/// definition, with the same turboshard and recorder, on the same operating
/// system and architecture. A trace is a candidate for a later run only when
/// the weak keys agree.
#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Serialize,
    Deserialize,
    TypeGenerator,
)]
#[serde(transparent)]
pub struct WeakKey(
    #[generator(produce::<String>().with().chars('a'..='f').len(16usize..=16))]
    String,
);

impl WeakKey {
    /// # Derive Weak Key
    ///
    /// Hashes the basis with the versions of turboshard and the recorder, the
    /// operating system and the architecture.
    #[must_use]
    pub fn derive_weak_key(basis: &TaskBasis) -> Self {
        Self(hash_parts(&[
            "trace-weak",
            &basis.command.len().to_string(),
            &basis.command,
            &basis.definition,
            env!("CARGO_PKG_VERSION"),
            RECORDER_VERSION,
            std::env::consts::OS,
            std::env::consts::ARCH,
        ]))
    }
}

impl std::fmt::Display for WeakKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// # Trace Key
///
/// Identifies one stored trace: the task, its weak key, and the run attempt
/// that recorded it.
#[derive(Debug, Clone, PartialEq, Eq, TypeGenerator)]
pub struct TraceKey {
    /// The repository in `owner/name` form.
    pub repository: String,
    /// The task that was traced.
    pub task: TaskKey,
    /// The weak key of the task's command.
    pub weak: WeakKey,
    /// The workflow run that recorded the trace.
    pub run: RunId,
    /// The attempt of that run.
    pub attempt: RunAttempt,
}

impl TraceKey {
    /// # Trace Artifact Hash
    ///
    /// Derives the hash that this trace is stored under.
    #[must_use]
    pub fn derive_trace_hash(&self) -> String {
        hash_parts(&[
            "trace",
            self.repository.as_str(),
            &self.task.to_string(),
            &self.weak.0,
            &self.run.0.to_string(),
            &self.attempt.0.to_string(),
        ])
    }
}

#[cfg(test)]
mod key_tests;
