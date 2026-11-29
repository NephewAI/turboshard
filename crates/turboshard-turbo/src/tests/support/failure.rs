/// What fails a case before its assertions run.
#[derive(Debug, thiserror::Error)]
pub(crate) enum TestFailure {
    /// The disk refused.
    #[error(transparent)]
    Io(#[from] std::io::Error),
    /// A path was not absolute.
    #[error(transparent)]
    Path(#[from] turbopath::PathError),
    /// Turbo's graph failed.
    #[error(transparent)]
    TaskGraph(#[from] crate::graph::GraphError),
    /// A shard failed to run.
    #[error(transparent)]
    ShardRunner(#[from] crate::shard::ShardError),
    /// The cache failed.
    #[error(transparent)]
    Cache(#[from] crate::cache::CacheError),
    /// A command exited unsuccessfully.
    #[error("`{0}` failed")]
    Command(String),
}
