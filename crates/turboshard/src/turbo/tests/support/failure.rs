/// What fails a case before its assertions run.
#[derive(Debug, thiserror::Error)]
pub(in crate::turbo) enum Failure {
    /// The disk refused.
    #[error(transparent)]
    Io(#[from] std::io::Error),
    /// A path was not absolute.
    #[error(transparent)]
    Path(#[from] turbopath::PathError),
    /// Turbo's graph failed.
    #[error(transparent)]
    Graph(#[from] crate::turbo::graph::GraphError),
    /// A shard failed to run.
    #[error(transparent)]
    Shard(#[from] crate::turbo::shard::ShardError),
    /// The cache failed.
    #[error(transparent)]
    Cache(#[from] crate::turbo::cache::CacheError),
    /// A command exited unsuccessfully.
    #[error("`{0}` failed")]
    Command(String),
}
