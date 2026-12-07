//! Shards: a runner's units, rendered as a matrix entry.

mod draft;
mod entry;
mod env;
mod renderer;

use std::collections::BTreeSet;

use serde::Serialize;

use crate::names::CapName;
use crate::shards::matrix::MatrixEntry;
use crate::tasks::input::TaskKey;

pub(crate) use draft::ShardDraft;
pub(crate) use renderer::ShardRenderer;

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
