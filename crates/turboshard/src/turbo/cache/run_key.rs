//! One run attempt of a repository.

use bolero_generator::TypeGenerator;
use turboshard_plan::ShardName;

use super::ArtifactHash;
use crate::environment::{Repository, RunAttempt, RunId};

/// One run attempt of a repository.
#[derive(Debug, Clone, PartialEq, Eq, TypeGenerator)]
pub struct RunKey {
    /// The repository, `owner/name`.
    pub repository: Repository,
    /// The workflow run.
    pub run: RunId,
    /// The attempt.
    pub attempt: RunAttempt,
}

impl RunKey {
    /// The hash a plan is stored under.
    #[must_use]
    pub fn plan_hash(&self) -> ArtifactHash {
        ArtifactHash::of(&[
            "plan",
            self.repository.as_ref(),
            &self.run.0.to_string(),
            &self.attempt.0.to_string(),
        ])
    }

    /// The hash one shard's failed list is stored under.
    #[must_use]
    pub fn failed_hash(&self, shard: &ShardName) -> ArtifactHash {
        ArtifactHash::of(&[
            "failed",
            self.repository.as_ref(),
            &self.run.0.to_string(),
            &self.attempt.0.to_string(),
            &shard.to_string(),
        ])
    }
}
