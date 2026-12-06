//! Task hashes through the stock walk and through the shared one.

use turbopath::AbsoluteSystemPathBuf;
use turboshard_turbo::{
    LoadOptions, LoadedGraph, TaskGraph, TurboSettings,
    graph::{GraphWalk, PackageManagerCheck},
};

use crate::error::ParityError;

/// What comparing a repository's hashes came to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HashOutcome {
    /// Both walks hashed every task alike.
    Hashed,
    /// Both walks failed to build the run, with the same error.
    BothFailed,
}

/// A repository whose run turbo builds through either walk.
#[derive(Debug)]
pub struct HashProbe {
    /// The repository.
    root: AbsoluteSystemPathBuf,
    /// The tasks to request.
    tasks: Vec<String>,
    /// Whether the package manager must be one turbo knows.
    package_manager: PackageManagerCheck,
}

impl HashProbe {
    /// A probe of `root` requesting `tasks`.
    #[must_use]
    pub fn new(
        root: AbsoluteSystemPathBuf,
        tasks: Vec<String>,
        package_manager: PackageManagerCheck,
    ) -> Self {
        Self {
            root,
            tasks,
            package_manager,
        }
    }

    /// Builds turbo's run both ways and compares every task's hash.
    pub fn compare_case(&self, case: &str) -> Result<HashOutcome, ParityError> {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .map_err(|error| ParityError::Setup(error.to_string()))?;
        let loads = async {
            let stock = self.load_walk(GraphWalk::Stock).await;
            (stock, self.load_walk(GraphWalk::Shared).await)
        };
        match runtime.block_on(loads) {
            (Err(a), Err(b)) if a.to_string() == b.to_string() => {
                Ok(HashOutcome::BothFailed)
            }
            (Err(error), _) | (_, Err(error)) => Err(error),
            (Ok(stock), Ok(shared)) => {
                Self::check_same_walks(case, &stock, &shared)
                    .map(|()| HashOutcome::Hashed)
            }
        }
    }

    /// Builds turbo's run through `walk`.
    async fn load_walk(
        &self,
        walk: GraphWalk,
    ) -> Result<LoadedGraph, ParityError> {
        let options = LoadOptions {
            tasks: self.tasks.clone(),
            walk,
            affected_base: None,
            settings: TurboSettings::default(),
            package_manager: self.package_manager,
            staging: self.root.as_std_path().to_path_buf(),
        };
        TaskGraph::load_graph(self.root.clone(), options)
            .await
            .map_err(ParityError::from)
    }

    /// Fails when the walks built other tasks or hashed one differently.
    fn check_same_walks(
        case: &str,
        stock: &LoadedGraph,
        shared: &LoadedGraph,
    ) -> Result<(), ParityError> {
        let (stock, shared) = (&stock.graph.tasks, &shared.graph.tasks);
        (stock.len() == shared.len()).then_some(()).ok_or_else(|| {
            ParityError::Disagree(format!(
                "{case}: the walks built different tasks"
            ))
        })?;
        let differing =
            stock.iter().zip(shared).find(|((key_a, a), (key_b, b))| {
                key_a != key_b
                    || a.hash != b.hash
                    || a.hash_reason != b.hash_reason
            });
        differing.map_or(Ok(()), |((key_a, a), (_, b))| {
            Err(ParityError::Disagree(format!(
                "{case}: {key_a} hashes {:?} on the disk and {:?} in memory",
                a.hash, b.hash
            )))
        })
    }
}
