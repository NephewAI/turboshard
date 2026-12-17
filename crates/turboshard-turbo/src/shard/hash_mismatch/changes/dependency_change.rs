//! A dependency task whose hash differs between the plan and the shard.

use std::fmt;

use bolero_generator::TypeGenerator;
use turboshard_plan::{ShortHash, TaskHash, TaskKey};

/// # Dependency Hash Change
///
/// A dependency task whose hash differs between the plan and the shard. A
/// task's hash folds in its dependencies' hashes, so the difference is
/// inherited from here.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, TypeGenerator)]
pub struct DependencyChange {
    /// The dependency task.
    pub task: TaskKey,
    /// The dependency's hash in the plan.
    pub plan: ShortHash,
    /// The dependency's hash in the shard.
    pub shard: ShortHash,
}

impl DependencyChange {
    /// # Compare Dependency Hash
    ///
    /// Returns the change when the dependency `task` has a different hash in
    /// the shard than in the plan, or `None` when they match.
    #[must_use]
    pub fn compare_hashes(
        task: &TaskKey,
        plan: &TaskHash,
        shard: &TaskHash,
    ) -> Option<Self> {
        (plan != shard).then(|| Self {
            task: task.clone(),
            plan: ShortHash::from_full_hash(&plan.0),
            shard: ShortHash::from_full_hash(&shard.0),
        })
    }
}

impl fmt::Display for DependencyChange {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self { task, plan, shard } = self;
        write!(f, "{task}  plan {plan}  shard {shard}")
    }
}
