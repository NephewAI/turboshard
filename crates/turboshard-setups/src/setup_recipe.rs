//! What the config says about a setup: the action to run, or the steps.

mod action_target;

use std::collections::{BTreeMap, BTreeSet};
use turboshard_config::StepInput;

use github_actions_models::workflow::job::Step;
use turboshard_plan::{CapName, EnvVar};

use turboshard_config::ActionRef;

pub(crate) use action_target::ActionTarget;

/// A setup capability's recipe, as the config holds it.
#[derive(Debug)]
pub struct SetupRecipe {
    /// The capability this sets up.
    pub capability: CapName,
    /// What runs.
    pub body: SetupBody,
    /// Setups that start before this one, beyond those whose outputs it reads.
    pub after: BTreeSet<CapName>,
}

/// What a setup runs.
#[derive(Debug)]
pub enum SetupBody {
    /// One action, run as a step whose id is the capability's name.
    Action(ActionUse),
    /// Steps as a job holds them, and the `post:` steps run at the end.
    Steps {
        /// The steps.
        steps: Vec<Step>,
        /// The post steps.
        post: Vec<Step>,
    },
}

/// An action to run, with its inputs and env.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActionUse {
    /// Which action.
    pub uses: ActionRef,
    /// Its inputs; values may hold `${{ }}`.
    pub with: BTreeMap<StepInput, String>,
    /// Env for the step; values may hold `${{ }}`.
    pub env: BTreeMap<EnvVar, String>,
}
