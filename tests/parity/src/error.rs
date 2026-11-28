//! What can go wrong comparing the walks.

/// A failed comparison, or a failure to set one up.
#[derive(Debug, thiserror::Error)]
pub enum ParityError {
    /// Writing a fixture or reading one failed.
    #[error("fixture io: {0}")]
    Io(#[from] std::io::Error),
    /// A walk failed.
    #[error("walk: {0}")]
    Walk(#[from] globwalk::WalkError),
    /// A path was not valid.
    #[error("path: {0}")]
    Path(#[from] turbopath::PathError),
    /// Turbo's run could not be built.
    #[error("turbo: {0}")]
    Turbo(#[from] turboshard::turbo::graph::GraphError),
    /// A glob or the runtime could not be set up.
    #[error("setup: {0}")]
    Setup(String),
    /// The walks disagreed, or a case did not show what it should.
    #[error("{0}")]
    Disagree(String),
}
