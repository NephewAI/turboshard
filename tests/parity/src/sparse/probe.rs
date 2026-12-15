//! Task hashes in sparse clones of a repository against a full clone's.

use turbopath::AbsoluteSystemPathBuf;
use turboshard_turbo::{GraphWalk, LoadedGraph};

use super::clone::SparseClone;
use super::package_set::PackageSet;
use crate::error::ParityError;
use crate::probe::HashProbe;

/// What comparing a repository's hashes in sparse clones came to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SparseOutcome {
    /// Every task of the sets hashed alike; this many hashes were compared.
    Compared(usize),
    /// No package could be checked: the run did not build, or every package
    /// needs the whole repository.
    Skipped,
}

/// A repository whose run turbo builds in sparse clones.
#[derive(Debug)]
pub struct SparseProbe {
    /// The repository.
    root: AbsoluteSystemPathBuf,
    /// The tasks to request.
    tasks: Vec<String>,
}

impl SparseProbe {
    /// A probe of `root` requesting `tasks`.
    #[must_use]
    pub fn new(root: AbsoluteSystemPathBuf, tasks: Vec<String>) -> Self {
        Self { root, tasks }
    }

    /// Builds turbo's run in a sparse clone for each of the first packages'
    /// sets of patterns, and compares the hashes of the tasks that set serves
    /// with a whole clone's.
    pub fn compare_sparse(
        &self,
        case: &str,
    ) -> Result<SparseOutcome, ParityError> {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .map_err(|error| ParityError::Setup(error.to_string()))?;
        runtime.block_on(self.compare_sparse_clones(case))
    }

    /// Lists the `globalDependencies` of the root `turbo.json` as patterns.
    fn read_global_patterns(&self) -> Vec<String> {
        let path = self.root.as_std_path().join("turbo.json");
        let json = std::fs::read_to_string(path).ok().and_then(|text| {
            let lines = text.lines();
            let plain =
                lines.filter(|line| !line.trim_start().starts_with("//"));
            let plain = plain.collect::<Vec<_>>().join("\n");
            serde_json::from_str::<serde_json::Value>(&plain).ok()
        });
        let listed = json.and_then(|json| {
            json.get("globalDependencies")?.as_array().cloned()
        });
        listed
            .into_iter()
            .flatten()
            .filter_map(|each| each.as_str().map(str::to_owned))
            .filter(|glob| !glob.starts_with(['!', '$']))
            .map(|glob| format!("/{glob}"))
            .collect()
    }

    /// Loads the graph of the clone at `root` on the shared walk.
    async fn load_clone(
        &self,
        root: AbsoluteSystemPathBuf,
    ) -> Result<LoadedGraph, ParityError> {
        HashProbe::new(root, self.tasks.clone())
            .load_walk(GraphWalk::Shared)
            .await
    }

    /// Makes the sparse clones and compares each against the whole one.
    async fn compare_sparse_clones(
        &self,
        case: &str,
    ) -> Result<SparseOutcome, ParityError> {
        let whole = SparseClone::clone_whole(self.root.as_std_path())?;
        let Ok(full) = self.load_clone(whole.find_root()?).await else {
            return Ok(SparseOutcome::Skipped);
        };
        let sets = PackageSet::list_sets(&full, &self.read_global_patterns());
        let mut compared = 0;
        for set in &sets {
            let from = self.root.as_std_path();
            let clone = SparseClone::clone_patterns(from, &set.patterns)?;
            let sparse = self.load_clone(clone.find_root()?).await?;
            let same = Self::count_same_hashes(case, set, &full, &sparse)?;
            compared = usize::saturating_add(compared, same);
        }
        Ok(if sets.is_empty() {
            SparseOutcome::Skipped
        } else {
            SparseOutcome::Compared(compared)
        })
    }

    /// Counts the set's tasks that hash alike in both graphs, failing on the
    /// first that does not.
    fn count_same_hashes(
        case: &str,
        set: &PackageSet,
        full: &LoadedGraph,
        sparse: &LoadedGraph,
    ) -> Result<usize, ParityError> {
        set.tasks.iter().try_fold(0usize, |count, key| {
            let (a, b) = (
                full.graph.tasks.find_task(key),
                sparse.graph.tasks.find_task(key),
            );
            let same = a.zip(b).is_some_and(|(a, b)| {
                a.hash == b.hash && a.hash_reason == b.hash_reason
            });
            same.then_some(count.saturating_add(1)).ok_or_else(|| {
                ParityError::Disagree(format!(
                    "{case}: {key} hashes {:?} in a full clone and {:?} in a \
                     sparse one of {:?}",
                    a.map(|task| &task.hash),
                    b.map(|task| &task.hash),
                    set.patterns
                ))
            })
        })
    }
}
