//! Which walk answers the input globs.

use bolero_generator::TypeGenerator;
use turborepo_run::builder::RunBuilder;

/// Which walk answers the input globs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub enum GraphWalk {
    /// The fork's shared walk, which hashes the tree once.
    Shared,
    /// Turbo's own disk walk, as `turbo run` does.
    Stock,
}

impl GraphWalk {
    /// The walk that is not this one.
    pub(super) const fn to_other(self) -> Self {
        match self {
            Self::Shared => Self::Stock,
            Self::Stock => Self::Shared,
        }
    }

    /// The builder set to hash with this walk.
    pub(super) fn with_walk_on(self, builder: RunBuilder) -> RunBuilder {
        match self {
            Self::Shared => builder.with_tree_snapshot(),
            Self::Stock => builder,
        }
    }
}
