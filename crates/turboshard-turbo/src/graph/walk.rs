//! The walks that hash a task's input globs.

use bolero_generator::TypeGenerator;
use turborepo_run::builder::RunBuilder;

/// # Input Glob Walk
///
/// The walk that hashes the tasks' input globs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub enum GraphWalk {
    /// The shared walk from the turbo fork, which hashes the working tree once
    /// for every task.
    Shared,
    /// Turbo's own walk of the disk, as `turbo run` does it.
    Stock,
}

impl GraphWalk {
    /// Returns the walk that is not this one.
    pub(super) const fn other_walk(self) -> Self {
        match self {
            Self::Shared => Self::Stock,
            Self::Stock => Self::Shared,
        }
    }

    /// Returns the run builder set to hash with this walk.
    pub(super) fn apply_to_builder(self, builder: RunBuilder) -> RunBuilder {
        match self {
            Self::Shared => builder.with_tree_snapshot(),
            Self::Stock => builder,
        }
    }
}
