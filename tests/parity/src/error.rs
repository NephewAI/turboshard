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
    /// A glob was not valid.
    #[error("glob: {0}")]
    Glob(String),
    /// Turbo's run could not be built.
    #[error("turbo: {0}")]
    Turbo(#[from] turboshard::turbo::graph::GraphError),
    /// The tokio runtime could not start.
    #[error("runtime: {0}")]
    Runtime(String),
    /// The walks found different files.
    #[error(
        "{case}: {key}\nonly on disk: {only_disk:?}\n\
         only in memory: {only_memory:?}"
    )]
    FilesDiffer {
        /// The case and package.
        case: String,
        /// The input key.
        key: String,
        /// Files only the disk walk found.
        only_disk: Vec<String>,
        /// Files only the shared walk found.
        only_memory: Vec<String>,
    },
    /// The walks gave a task different hashes.
    #[error("{case}: {task} hashes {stock} on the disk and {shared} in memory")]
    HashesDiffer {
        /// The case.
        case: String,
        /// The task.
        task: String,
        /// The stock walk's hash.
        stock: String,
        /// The shared walk's hash.
        shared: String,
    },
    /// The walks built different task sets.
    #[error("{case}: the walks built different tasks")]
    TasksDiffer {
        /// The case.
        case: String,
    },
    /// The snapshot answered no key of a case from memory.
    #[error("{case}: the snapshot answered nothing from memory")]
    NothingFromMemory {
        /// The case.
        case: String,
    },
    /// Both walks failed to build the run of a case that should build.
    #[error("{case}: neither walk built the run")]
    BothFailed {
        /// The case.
        case: String,
    },
    /// A key that links cannot reach fell back to the disk.
    #[error("{key} fell back to the disk")]
    FellBack {
        /// The input key.
        key: String,
    },
}
