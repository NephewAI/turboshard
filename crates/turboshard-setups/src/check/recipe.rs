//! This module holds the setup recipe, which is what the config says about one
//! setup.

mod target;

use std::collections::BTreeSet;

use github_actions_models::workflow::job::Step;
use turboshard_plan::CapName;

pub(crate) use target::ActionTarget;

/// # Setup Recipe
///
/// The steps and post steps that provide one capability, as the config holds
/// them.
#[derive(Debug)]
pub struct SetupRecipe {
    /// The capability that this recipe sets up.
    pub capability: CapName,
    /// The steps of the setup, in the form that a workflow job holds them.
    pub steps: Vec<Step>,
    /// The `post:` steps, which run at the end of the shard.
    pub post: Vec<Step>,
    /// Capabilities whose setups start before this one, in addition to those
    /// whose outputs this setup reads.
    pub after: BTreeSet<CapName>,
}
