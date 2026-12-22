//! The components of a task hash that a shard compares with its own to name
//! what differs.

use std::collections::BTreeMap;

use bolero_generator::{TypeGenerator, produce};
use serde::{Deserialize, Serialize};

use crate::names::{EnvVar, ShortHash};

/// # Task Hash Parts
///
/// The components of a task's hash that can differ between the plan job and
/// the shard without a change to the repository: the global hash, the external
/// dependencies' hash, the hash of the task's resolved definition, and the hash
/// of each environment variable's value. Each is shortened, because the shard
/// only compares them.
///
/// # Examples
///
/// ```
/// use turboshard_plan::TaskHashParts;
///
/// let parts = TaskHashParts::from_full_hashes(
///     "0123456789abcdef",
///     "bbbbbbbbbbbbbbbb",
///     Some("fedcba9876543210"),
///     "aaaaaaaaaaaaaaaa",
///     ["NEPHEW_TEST_SEED=3f79bb7b435b0532"],
/// );
/// assert_eq!(parts.global.0, "01234567");
/// assert_eq!(parts.env.len(), 1);
/// ```
#[derive(
    Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TypeGenerator,
)]
pub struct TaskHashParts {
    /// The global hash that the task's package folds in.
    pub global: ShortHash,
    /// The global hash without the root's dependencies: the global dependency
    /// files, the global environment values and the engines.
    pub global_inputs: ShortHash,
    /// The hash of the package's external dependencies; `None` when turbo has
    /// none, as in a single-package repository.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub external: Option<ShortHash>,
    /// The hash of the task's resolved definition: its package directory,
    /// outputs, arguments, environment settings and command.
    pub definition: ShortHash,
    /// The hash of the value of each hashed environment variable. Empty means
    /// that the task hashes none.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    #[generator(
        produce::<BTreeMap<_, _>>()
            .with()
            .len(0usize..=2)
    )]
    pub env: BTreeMap<EnvVar, ShortHash>,
}

impl ShortHash {
    /// # Abbreviate Hash
    ///
    /// Keeps the first eight characters of `full`.
    #[must_use]
    pub fn from_full_hash(full: &str) -> Self {
        Self(full.chars().take(8).collect())
    }
}

impl TaskHashParts {
    /// # Shorten Component Hashes
    ///
    /// Builds the parts from the components' full hashes. `env` holds one
    /// `NAME=<sha256 of the value>` pair per hashed variable, as turbo prints
    /// it; a pair without `=` is skipped.
    #[must_use]
    pub fn from_full_hashes<'a>(
        global: &str,
        global_inputs: &str,
        external: Option<&str>,
        definition: &str,
        env: impl IntoIterator<Item = &'a str>,
    ) -> Self {
        let pairs = env.into_iter().filter_map(|pair| pair.split_once('='));
        Self {
            global: ShortHash::from_full_hash(global),
            global_inputs: ShortHash::from_full_hash(global_inputs),
            external: external.map(ShortHash::from_full_hash),
            definition: ShortHash::from_full_hash(definition),
            env: pairs
                .map(|(name, hash)| {
                    (EnvVar::from(name), ShortHash::from_full_hash(hash))
                })
                .collect(),
        }
    }
}
