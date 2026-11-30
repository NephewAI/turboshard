//! What the config says about a setup: the action to run, or the steps.

mod target;

use crate::names::InputName;
use std::collections::{BTreeMap, BTreeSet};

use github_actions_models::workflow::job::Step;
use turboshard_plan::{CapName, EnvVar};

use turboshard_config::ActionRef;

pub(crate) use target::ActionTarget;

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
    pub with: BTreeMap<InputName, String>,
    /// Env for the step; values may hold `${{ }}`.
    pub env: BTreeMap<EnvVar, String>,
}

/// A step's id, which `steps.<id>` reads.
#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    serde::Serialize,
    serde::Deserialize,
    ::bolero_generator::TypeGenerator,
)]
#[serde(transparent)]
pub struct StepId(pub String);

impl From<&str> for StepId {
    fn from(text: &str) -> Self {
        Self(text.to_owned())
    }
}

impl From<String> for StepId {
    fn from(text: String) -> Self {
        Self(text)
    }
}

impl std::fmt::Display for StepId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
