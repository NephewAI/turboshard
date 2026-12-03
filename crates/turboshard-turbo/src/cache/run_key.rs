//! One run attempt of a repository.

use bolero_generator::TypeGenerator;
use turboshard_plan::{RunAttempt, RunId, ShardName};

use super::artifact_hash::hash_parts;

/// One run attempt of a repository.
#[derive(Debug, Clone, PartialEq, Eq, TypeGenerator)]
pub struct RunKey {
    /// The repository, `owner/name`.
    pub repository: String,
    /// The workflow run.
    pub run: RunId,
    /// The attempt.
    pub attempt: RunAttempt,
}

impl RunKey {
    /// The hash a plan is stored under.
    #[must_use]
    pub fn derive_plan_hash(&self) -> String {
        hash_parts(&[
            "plan",
            self.repository.as_str(),
            &self.run.0.to_string(),
            &self.attempt.0.to_string(),
        ])
    }

    /// The hash one shard's failed list is stored under.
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
