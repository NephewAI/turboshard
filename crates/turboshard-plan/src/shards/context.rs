//! The run, shard and template-context types that a template renders against.

use std::collections::{BTreeMap, BTreeSet};

use bolero_generator::TypeGenerator;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::names::{
    CapName, Event, JobGroup, PoolName, Sha, TemplateVariable, VarValue,
};
use crate::runners::profile::ShardProfile;

/// # Workflow Run Id
///
/// The id of the GitHub workflow run that is being planned.
#[derive(
    Debug,
    Clone,
    Copy,
    Default,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    Serialize,
    Deserialize,
    JsonSchema,
    TypeGenerator,
)]
#[serde(transparent)]
pub struct RunId(pub u64);

/// # Workflow Run Attempt
///
/// The attempt number of the workflow run, counting from 1.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    Serialize,
    Deserialize,
    JsonSchema,
    TypeGenerator,
)]
#[serde(transparent)]
pub struct RunAttempt(pub u32);

/// # Shard Index
///
/// The position of a shard in its job group, counting from 1.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    Serialize,
    Deserialize,
    JsonSchema,
    TypeGenerator,
)]
#[serde(transparent)]
pub struct ShardIndex(pub u16);

/// # Run Context
///
/// The values that identify the workflow run being planned: its id, its
/// attempt, its commit and the event that triggered it. They come from GitHub.
#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    Default,
    Serialize,
    Deserialize,
    JsonSchema,
    TypeGenerator,
)]
pub struct RunContext {
    /// The id of the workflow run.
    pub run_id: RunId,
    /// The attempt number of the workflow run.
    pub run_attempt: RunAttempt,
    /// The commit that the run builds.
    pub sha: Sha,
    /// The event that triggered the run.
    pub event: Event,
}

impl Default for RunAttempt {
    fn default() -> Self {
        Self(1)
    }
}

/// # Template Variables
///
/// The `vars` input of the action. A `{key}` in a template reads the value of a
/// key.
pub type TemplateVars = BTreeMap<TemplateVariable, VarValue>;

/// # Template Context
///
/// Everything that a template can name when it renders for one shard.
#[derive(Debug, Clone, Copy)]
pub struct TemplateContext<'a> {
    /// The identity of the workflow run.
    pub run: &'a RunContext,
    /// The `vars` input of the action.
    pub vars: &'a TemplateVars,
    /// The job group of the shard.
    pub group: &'a JobGroup,
    /// The pool that the shard runs on.
    pub pool: &'a PoolName,
    /// The position of the shard in its group, counting from 1.
    pub index: ShardIndex,
    /// The shard profile of the pool.
    pub profile: &'a ShardProfile,
    /// The capabilities that the shard's units need, both host and setup.
    pub needs: &'a BTreeSet<CapName>,
    /// The host capabilities of the pool.
    pub has: &'a [CapName],
}
