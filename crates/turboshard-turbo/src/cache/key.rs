//! The key that identifies a run attempt and the artifact hashes derived from
//! it.

use bolero_generator::TypeGenerator;
use turboshard_plan::{RunAttempt, RunId, ShardName};

use super::hash::hash_parts;

/// # Run Attempt Key
///
/// Identifies one attempt of one workflow run of a repository, and derives the
/// cache hashes of that attempt's stored values.
#[derive(Debug, Clone, PartialEq, Eq, TypeGenerator)]
pub struct RunKey {
    /// The repository in `owner/name` form.
    pub repository: String,
    /// The GitHub workflow run id.
    pub run: RunId,
    /// The attempt number of the workflow run, starting at 1.
    pub attempt: RunAttempt,
}

impl RunKey {
    /// # Plan Artifact Hash
    ///
    /// Derives the hash that this attempt's plan is stored under.
    #[must_use]
    pub fn derive_plan_hash(&self) -> String {
        hash_parts(&[
            "plan",
            self.repository.as_str(),
            &self.run.0.to_string(),
            &self.attempt.0.to_string(),
        ])
    }

    /// # Failed List Artifact Hash
    ///
    /// Derives the hash that one shard's failed task list is stored under.
    #[must_use]
    pub fn derive_failed_hash(&self, shard: &ShardName) -> String {
        hash_parts(&[
            "failed",
            self.repository.as_str(),
            &self.run.0.to_string(),
            &self.attempt.0.to_string(),
            &shard.to_string(),
        ])
    }
}
