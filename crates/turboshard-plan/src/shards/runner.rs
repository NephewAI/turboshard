//! The [`RunnerShard`] type: one runner's units, rendered as a matrix entry.

mod dependencies;
mod draft;
mod entry;
mod env;
mod rank;
mod renderer;
mod sparse;

use std::collections::BTreeSet;

use serde::Serialize;

use crate::names::CapName;
use crate::shards::matrix::MatrixEntry;
use crate::tasks::input::TaskKey;

pub(crate) use draft::ShardDraft;
pub(crate) use renderer::ShardRenderer;

/// # Runner Shard
///
/// One runner of the plan: its matrix entry together with the units, tasks and
/// capabilities on it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RunnerShard {
    /// The matrix entry that the workflow reads.
    #[serde(flatten)]
    pub entry: MatrixEntry,
    /// The index of the pool that the shard runs on.
    #[serde(skip)]
    pub(crate) pool: usize,
    /// The positions of the units on the shard.
    #[serde(skip)]
    pub(crate) units: Vec<usize>,
    /// The planned tasks on the shard, sorted by id. Prerequisite tasks are not
    /// listed.
    #[serde(skip)]
    pub planned: Vec<TaskKey>,
    /// The setup capabilities that the shard's tasks need.
    #[serde(skip)]
    pub setup: BTreeSet<CapName>,
    /// Every capability that the shard's units need, both host and setup.
    #[serde(skip)]
    pub needs: BTreeSet<CapName>,
}
