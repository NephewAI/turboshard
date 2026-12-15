//! The key that identifies a plan step of a run attempt and the artifact
//! hashes derived from it.

use bolero_generator::TypeGenerator;
use turboshard_plan::{PlanStep, RunAttempt, RunId};

use super::hash::hash_parts;

/// # Plan Key
///
/// Identifies the plan that one step stored in one attempt of one workflow run
/// of a repository, and derives the cache hash of that stored plan.
#[derive(Debug, Clone, PartialEq, Eq, TypeGenerator)]
pub struct RunKey {
    /// The repository in `owner/name` form.
    pub repository: String,
    /// The GitHub workflow run id.
    pub run: RunId,
    /// The attempt number of the workflow run, starting at 1.
    pub attempt: RunAttempt,
    /// The step that stored the plan, which tells apart the plans of one run
    /// attempt.
    pub step: PlanStep,
}

impl RunKey {
    /// # Plan Artifact Hash
    ///
    /// Derives the hash that this step's plan is stored under.
    #[must_use]
    pub fn derive_plan_hash(&self) -> String {
        hash_parts(&[
            "plan",
            self.repository.as_str(),
            &self.run.0.to_string(),
            &self.attempt.0.to_string(),
            self.step.job.as_str(),
            self.step.action.as_str(),
        ])
    }
}
