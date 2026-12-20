//! The keys that a stored trace goes under: the weak key that groups the
//! traces of the same command, and the key of one stored trace.

use bolero_generator::{TypeGenerator, produce};
use serde::{Deserialize, Serialize};
use turboshard_plan::{RunAttempt, RunId, ShardName, ShortHash};

use crate::cache::hash::hash_parts;

/// The version of the recorder and the trace format, which a different
/// recorder's traces must not share a weak key with.
const RECORDER_VERSION: &str = "1";

/// # Task Command Basis
///
/// What decides whether two runs of a task execute the same thing: the hash of
/// its resolved definition, which turbo folds its command, outputs, arguments
/// and environment settings into. The plan job reads it from turbo's task
/// hash parts and a shard from its run summary, shortened the same way.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskBasis {
    /// The shortened hash of the task's resolved definition.
    pub definition: ShortHash,
}

/// # Weak Trace Key
///
/// Groups the traces of one task that ran under the same resolved definition,
/// with the same turboshard and recorder, on the same operating system and
/// architecture. A trace is a candidate for a later run only when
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
            &basis.definition.0,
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

/// # Bundle Key
///
/// Identifies one stored bundle of traces: the traces that one shard of one run
/// attempt recorded.
#[derive(Debug, Clone, PartialEq, Eq, TypeGenerator)]
pub struct BundleKey {
    /// The repository in `owner/name` form.
    pub repository: String,
    /// The workflow run that recorded the traces.
    pub run: RunId,
    /// The attempt of that run.
    pub attempt: RunAttempt,
    /// The shard that recorded them.
    pub shard: ShardName,
}

impl BundleKey {
    /// # Bundle Artifact Hash
    ///
    /// Derives the hash that this bundle is stored under.
    #[must_use]
    pub fn derive_bundle_hash(&self) -> String {
        hash_parts(&[
            "trace-bundle",
            self.repository.as_str(),
            &self.run.0.to_string(),
            &self.attempt.0.to_string(),
            &self.shard.to_string(),
        ])
    }
}

#[cfg(test)]
mod key_tests;
