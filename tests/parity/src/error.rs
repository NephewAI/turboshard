//! What can go wrong comparing the walks.

/// A failed comparison, or a failure to set one up.
#[derive(Debug, thiserror::Error)]
pub enum ParityError {
    /// Writing a fixture or reading one failed.
    #[error("fixture io")]
    Io(#[from] std::io::Error),
    /// A walk failed.
    #[error("walk")]
    Walk(#[from] globwalk::WalkError),
    /// A path was not valid.
    #[error("path")]
    Path(#[from] turbopath::PathError),
    /// Turbo's run could not be built.
    #[error("turbo")]
    Turbo(#[from] turboshard_turbo::graph::GraphError),
    /// A glob or the runtime could not be set up.
    #[error("setup")]
    Setup(String),
    /// The walks disagreed, or a case did not show what it should.
    #[error("{0}")]
    Disagree(String),
}
