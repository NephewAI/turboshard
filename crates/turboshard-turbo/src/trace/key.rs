//! The keys that a stored trace goes under: the weak key that groups the
//! traces of the same command, and the key of one stored trace.

use std::collections::BTreeMap;

use bolero_generator::{TypeGenerator, produce};
use serde::{Deserialize, Serialize};
use turboshard_plan::{
    EnvVar, RunAttempt, RunId, ShardName, ShortHash, TaskHashParts,
};

use crate::cache::hash::hash_parts;

/// The version of the recorder and the trace format, which a different
/// recorder's traces must not share a weak key with.
const RECORDER_VERSION: &str = "3";

/// # Task Command Basis
///
/// What decides whether two runs of a task execute the same thing: the hash of
/// its resolved definition, which turbo folds its command, outputs, arguments
/// and environment settings into, the hash of the global inputs, and the hash
/// of the value of each variable the task hashes. The hashes of the installed
/// dependencies tell whether another architecture installs the same. The plan
/// job and a shard both read them from turbo's task hash parts, shortened the
/// same way.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskBasis {
    /// The shortened hash of the task's resolved definition.
    pub definition: ShortHash,
    /// The shortened hash of what every task takes from the root: the global
    /// dependency files, the global environment values and the engines.
    pub global_inputs: ShortHash,
    /// The shortened global hash, which holds the root's dependencies too.
    pub global: ShortHash,
    /// The shortened hash of the package's external dependencies, or `None`
    /// when turbo has none, as in a single-package repository.
    pub external: Option<ShortHash>,
    /// The shortened hash of each hashed variable's value.
    pub env: BTreeMap<EnvVar, ShortHash>,
}

impl TaskBasis {
    /// # From Hash Parts
    ///
    /// Takes what keys a trace from turbo's parts of the task's hash.
    #[must_use]
    pub fn from_parts(parts: &TaskHashParts) -> Self {
        Self {
            definition: parts.definition.clone(),
            global_inputs: parts.global_inputs.clone(),
            global: parts.global.clone(),
            external: parts.external.clone(),
            env: parts.env.clone(),
        }
    }
}

/// # Weak Trace Key
///
/// Groups the traces of one task that ran under the same resolved definition
/// and values of hashed variables, with the same turboshard and recorder, on
/// the same operating system. The traces also share the architecture or, under
/// a portable key, the installed dependencies. A trace is a candidate for a
/// later run only when a key of the one agrees with the other's.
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
        let machine = std::env::consts::ARCH;
        Self::hash_basis(basis, "trace-weak", &basis.global_inputs, machine)
    }

    /// # Derive Portable Key
    ///
    /// Hashes the basis as a weak key does, but with the installed dependencies
    /// in place of the architecture. A lockfile can change what only another
    /// architecture installs, which a trace does not show, so a trace from one
    /// stands for the other only while the whole of these stays the same.
    #[must_use]
    pub fn derive_portable_key(basis: &TaskBasis) -> Self {
        let external = basis.external.as_ref().map_or("", |hash| &hash.0);
        Self::hash_basis(basis, "trace-portable", &basis.global, external)
    }

    /// Hashes the basis for the `kind` of key, with the root's `inputs` and
    /// what was `installed` as that kind tells them. The order of the parts is
    /// part of every stored key.
    fn hash_basis(
        basis: &TaskBasis,
        kind: &str,
        inputs: &ShortHash,
        installed: &str,
    ) -> Self {
        let env: Vec<String> = basis
            .env
            .iter()
            .map(|(name, hash)| format!("{name}={}", hash.0))
            .collect();
        let fixed = [
            kind,
            &basis.definition.0,
            &inputs.0,
            env!("CARGO_PKG_VERSION"),
            RECORDER_VERSION,
            std::env::consts::OS,
            installed,
        ];
        let parts: Vec<&str> = fixed
            .into_iter()
            .chain(env.iter().map(String::as_str))
            .collect();
        Self(hash_parts(&parts))
    }
}

impl std::fmt::Display for WeakKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// # Bundle Part Number
///
/// The place of a bundle among those that one shard stored, counted from 0
/// without gaps, so that a reader takes parts until one is missing.
#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, TypeGenerator,
)]
pub struct BundlePart(pub u32);

impl BundlePart {
    /// # Next Part Number
    ///
    /// The number that follows this one, which stays at the largest.
    #[must_use]
    pub const fn next_part(self) -> Self {
        Self(self.0.saturating_add(1))
    }
}

/// # Bundle Key
///
/// Identifies one stored bundle of traces: one part of the traces that one
/// shard of one run attempt recorded.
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
    /// Which of the shard's parts.
    pub part: BundlePart,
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
            &self.part.0.to_string(),
        ])
    }
}

#[cfg(test)]
mod key_tests;
