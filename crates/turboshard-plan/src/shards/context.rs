//! The values a template renders against, shard by shard.

use std::collections::{BTreeMap, BTreeSet};

use bolero_generator::TypeGenerator;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::names::{
    CapName, Event, JobGroup, PoolName, Sha, TemplateVariable, VarValue,
};
use crate::runners::profile::ShardProfile;

/// A workflow run's id.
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

/// A workflow run's attempt, from 1.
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

/// A shard's position in its job group, from 1.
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

/// What identifies the workflow run being planned.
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
    /// The run's id.
    pub run_id: RunId,
    /// The run's attempt.
    pub run_attempt: RunAttempt,
    /// The commit.
    pub sha: Sha,
    /// The triggering event.
    pub event: Event,
}

impl Default for RunAttempt {
    fn default() -> Self {
        Self(1)
    }
}

/// The plan's `vars` input: `{key}` in a template reads a key.
pub type TemplateVars = BTreeMap<TemplateVariable, VarValue>;

/// Everything a template can name, for one shard.
#[derive(Debug, Clone, Copy)]
pub struct TemplateContext<'a> {
    /// The run's identity.
    pub run: &'a RunContext,
    /// The plan's `vars` input.
    pub vars: &'a TemplateVars,
    /// The shard's job group.
    pub group: &'a JobGroup,
    /// The shard's pool.
    pub pool: &'a PoolName,
    /// The shard's position in its group.
    pub index: ShardIndex,
    /// The pool's shard profile.
    pub profile: &'a ShardProfile,
    /// The capabilities the shard's units need, host and setup alike.
    pub needs: &'a BTreeSet<CapName>,
    /// The pool's host capabilities.
    pub has: &'a [CapName],
}
