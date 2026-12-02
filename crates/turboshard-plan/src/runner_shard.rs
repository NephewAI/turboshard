//! Shards: a runner's units, rendered as a matrix entry.

mod env_renderer;
mod shard_draft;
mod shard_entry;
mod shard_renderer;

use std::collections::BTreeSet;

use serde::Serialize;

use crate::matrix_entry::MatrixEntry;
use crate::names::CapName;
use crate::task::TaskKey;

pub(crate) use shard_draft::ShardDraft;
pub(crate) use shard_renderer::ShardRenderer;

/// One runner of the plan.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RunnerShard {
    /// What the workflow reads.
    #[serde(flatten)]
    pub entry: MatrixEntry,
    /// The pool it runs on.
    #[serde(skip)]
    pub(crate) pool: usize,
    /// The units on it.
    #[serde(skip)]
    pub(crate) units: Vec<usize>,
    /// The planned tasks on it, sorted by id; prerequisites aren't listed.
    #[serde(skip)]
    pub planned: Vec<TaskKey>,
    /// The setup capabilities its tasks need.
    #[serde(skip)]
    pub setup: BTreeSet<CapName>,
    /// Every capability its units need, host and setup alike.
    #[serde(skip)]
    pub needs: BTreeSet<CapName>,
}
