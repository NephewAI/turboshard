//! Loads turbo's run into the planner's task graph and checks that both walks
//! hash alike.

use bolero_generator::TypeGenerator;
use turbopath::AbsoluteSystemPathBuf;
use turborepo_run::builder::RunBuilder;
use turborepo_run_opts::RunSelector;
use turborepo_signals::SignalHandler;
use turborepo_telemetry::events::command::CommandEventBuilder;
use turborepo_types::DryRunMode;
use turboshard_plan::{TaskHash, TaskList};

use super::reader::RunReader;
use super::workspace::WorkspaceReader;
use super::{LoadOptions, LoadedGraph};
use crate::TurboError;
use crate::cache::RemoteCache;
use crate::settings::has_remote_store;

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
        let input = setup.builder_input_for(&selector)?;
        let has_remote = has_remote_store(&input);
        let builder = RunBuilder::new(input, options.shared_client())?;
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
            has_remote,
        );
        let packages = WorkspaceReader::new(&run).read_layout();
        Ok(LoadedGraph {
            graph,
            cache,
            packages,
        })
    }
}
