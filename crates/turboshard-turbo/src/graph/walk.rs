//! Which walk answers the input globs.

/// Which walk answers the input globs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GraphWalk {
    /// The fork's shared walk, which hashes the tree once.
    Shared,
    /// Turbo's own disk walk, as `turbo run` does.
    Stock,
}
