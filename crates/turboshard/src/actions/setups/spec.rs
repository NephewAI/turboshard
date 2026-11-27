//! What the config says about a setup: the action to run, or the steps.

mod action_ref;
mod error;
mod pin;
mod target;

use std::collections::{BTreeMap, BTreeSet};

use github_actions_models::workflow::job::Step;
use turboshard_plan::{CapName, EnvVar};

use crate::environment::{InputName, InputValue};
use crate::readiness::EnvValue;

pub use action_ref::ActionRef;
pub use error::ActionRefError;
pub use pin::{CommitSha, RepoPath};

pub(crate) use target::Target;

text_type!(
    /// A step's id, which `steps.<id>` reads.
    StepId
);

/// A setup capability's recipe, as the config holds it.
#[derive(Debug)]
pub struct Setup {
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
    /// Workflow steps, written as a job holds them.
    Steps(Vec<Step>),
}

/// An action to run, with its inputs and env.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActionUse {
    /// Which action.
    pub uses: ActionRef,
    /// Its inputs; values may hold `${{ }}`.
    pub with: BTreeMap<InputName, InputValue>,
    /// Env for the step; values may hold `${{ }}`.
    pub env: BTreeMap<EnvVar, EnvValue>,
}
