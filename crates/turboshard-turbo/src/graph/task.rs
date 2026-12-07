//! Loads turbo's run into the planner's task graph and checks that both walks
//! hash alike.

use std::collections::BTreeSet;

use bolero_generator::TypeGenerator;
use turbopath::AbsoluteSystemPathBuf;
use turborepo_run::builder::RunBuilder;
use turborepo_run_opts::RunSelector;
use turborepo_signals::SignalHandler;
use turborepo_telemetry::events::command::CommandEventBuilder;
use turborepo_types::DryRunMode;
use turboshard_plan::{ReportCount, TaskHash, TaskKey, TaskList};

use super::reader::RunReader;
use super::{LoadOptions, LoadedGraph};
use crate::TurboError;
use crate::cache::RemoteCache;

/// The number of differing tasks that a walk disagreement error names.
const FIRST_DIFFERING: usize = 5;

/// # Turbo Task Graph
///
/// Every task of turbo's run in the form the planner takes, ordered by task id.
#[derive(Debug, Clone, Default, PartialEq, Eq, TypeGenerator)]
pub struct TaskGraph {
    /// The tasks of the run, ordered by task id.
    pub tasks: TaskList,
}

impl TaskGraph {
    /// # Load Task Graph
    ///
    /// Builds turbo's run for the repository at `root` on a blocking thread and
    /// reads its tasks and cache.
    pub async fn load_graph(
        root: AbsoluteSystemPathBuf,
        options: LoadOptions,
    ) -> Result<LoadedGraph, TurboError> {
        let handle = tokio::runtime::Handle::current();
        tokio::task::spawn_blocking(move || {
            handle.block_on(Self::build_run_graph(root, options))
        })
        .await
        .map_err(|error| TurboError::GraphThread(error.to_string()))?
    }

    /// # Verify Walks Agree
    ///
    /// Loads the graph again with the other walk and fails when any task hashes
    /// differently.
    pub async fn verify_walks(
        &self,
        root: AbsoluteSystemPathBuf,
        options: LoadOptions,
    ) -> Result<(), TurboError> {
        let other = Self::load_graph(root, options.with_other_walk()).await?;
        self.ensure_hashes_match(&other.graph)
    }

    /// Fails unless both graphs hold the same tasks with the same hashes.
    pub(super) fn ensure_hashes_match(
        &self,
        other: &Self,
    ) -> Result<(), TurboError> {
        let differing = self.differing_keys(other);
        if differing.is_empty() {
            return Ok(());
        }
        let total = ReportCount::from(differing.len());
        let first = differing.into_iter().take(FIRST_DIFFERING).collect();
        Err(TurboError::WalksDisagree { first, total })
    }

    /// Lists the tasks that the two graphs hash differently or hold in only one
    /// of them.
    fn differing_keys(&self, other: &Self) -> Vec<TaskKey> {
        let keys: BTreeSet<&TaskKey> = self
            .tasks
            .iter()
            .chain(other.tasks.iter())
            .map(|(key, _)| key)
            .collect();
        let hash = |graph: &Self, key: &TaskKey| {
            graph.tasks.find_task(key).map(|task| task.hash.clone())
        };
        let differs = |key: &&TaskKey| hash(self, key) != hash(other, key);
        keys.into_iter().filter(differs).cloned().collect()
    }

    /// # Task Hashes
    ///
    /// Iterates over the hash of every task that turbo computed one for.
    pub fn task_hashes(&self) -> impl Iterator<Item = &TaskHash> {
        self.tasks.iter().filter_map(|(_, task)| task.hash.as_ref())
    }

    /// Builds the run the way `turbo run --dry=json` does and reads its graph,
    /// cache and package directories.
    async fn build_run_graph(
        root: AbsoluteSystemPathBuf,
        options: LoadOptions,
    ) -> Result<LoadedGraph, TurboError> {
        let cache_root = root.clone();
        let setup = options.build_run_setup(root);
        let selector = RunSelector {
            dry_run: Some(DryRunMode::Json),
            ..RunSelector::default()
        };
        let builder =
            RunBuilder::new(setup.builder_input_for(&selector)?, None)?;
        let builder = options.walk.apply_to_builder(builder);
        let signals = SignalHandler::new(futures::stream::pending());
        let building = builder.build(&signals, CommandEventBuilder::new("run"));
        let (run, _analytics) = Box::pin(building).await?;
        let reader = RunReader::new(&run, &options).await?;
        let graph = reader.read_graph()?;
        let cache = RemoteCache::from_async_cache(
            run.run_cache().async_cache().clone(),
            cache_root,
            options.staging.clone(),
        );
        let packages = reader.read_package_dirs();
        Ok(LoadedGraph {
            graph,
            cache,
            packages,
        })
    }
}
