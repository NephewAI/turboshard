//! One run attempt of a repository.

use bolero_generator::TypeGenerator;
use turboshard_plan::ShardName;

use super::artifact_hash::hash_parts;
use crate::actions::api::recent::RunRef;
use crate::environment::{RunAttempt, RunContext, RunId};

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

/// The run variable that is unset.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("`{0}` isn't set: this isn't a GitHub Actions step")]
pub struct MissingRunVariable(pub &'static str);

impl RunKey {
    /// This attempt's key, or the variable the runner didn't set.
    pub fn of_context(run: &RunContext) -> Result<Self, MissingRunVariable> {
        let missing = MissingRunVariable;
        Ok(Self {
            repository: run
                .repository
                .clone()
                .ok_or(missing("GITHUB_REPOSITORY"))?,
            run: run.run_id.ok_or(missing("GITHUB_RUN_ID"))?,
            attempt: run.run_attempt.ok_or(missing("GITHUB_RUN_ATTEMPT"))?,
        })
    }

    /// The key of another attempt of the same repository.
    #[must_use]
    pub fn of_attempt(repository: String, run: RunRef) -> Self {
        Self {
            repository,
            run: RunId(run.run.0),
            attempt: RunAttempt(run.attempt.0),
        }
    }

    /// The hash a plan is stored under.
    #[must_use]
    pub fn plan_hash(&self) -> String {
        hash_parts(&[
            "plan",
            self.repository.as_str(),
            &self.run.0.to_string(),
            &self.attempt.0.to_string(),
        ])
    }

    /// The hash one shard's failed list is stored under.
    #[must_use]
    pub fn failed_hash(&self, shard: &ShardName) -> String {
        hash_parts(&[
            "failed",
            self.repository.as_str(),
            &self.run.0.to_string(),
            &self.attempt.0.to_string(),
            &shard.to_string(),
        ])
    }
}
