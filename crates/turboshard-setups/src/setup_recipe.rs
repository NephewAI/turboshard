//! What the config says about a setup: its steps and post steps.

mod action_target;

use std::collections::BTreeSet;

use github_actions_models::workflow::job::Step;
use turboshard_plan::CapName;

pub(crate) use action_target::ActionTarget;

/// A setup capability's recipe, as the config holds it.
#[derive(Debug)]
pub struct SetupRecipe {
    /// The capability this sets up.
    pub capability: CapName,
    /// Steps as a job holds them.
    pub steps: Vec<Step>,
    /// The `post:` steps, run at the shard's end.
    pub post: Vec<Step>,
    /// Setups that start before this one, beyond those whose outputs it reads.
    pub after: BTreeSet<CapName>,
}
