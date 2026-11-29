//! Every task of the run, as the planner takes them.

use std::collections::BTreeSet;

use bolero_generator::TypeGenerator;
use turbopath::AbsoluteSystemPathBuf;
use turborepo_run::builder::RunBuilder;
use turborepo_run_opts::RunSelector;
use turborepo_signals::SignalHandler;
use turborepo_telemetry::events::command::CommandEventBuilder;
use turborepo_types::DryRunMode;
use turboshard_plan::{CommaList, TaskCount, TaskHash, TaskKey, TaskList};

use super::reader::RunReader;
use super::{GraphError, GraphWalk, LoadOptions, LoadedGraph, PackageDirs};
use crate::cache::RemoteCache;

/// Differing tasks a walk disagreement names.
const FIRST_DIFFERING: usize = 5;

/// Every task of the run, as the planner takes them.
#[derive(Debug, Clone, Default, PartialEq, Eq, TypeGenerator)]
pub struct TaskGraph {
    /// The tasks, ordered by id.
    pub tasks: TaskList,
}

impl TaskGraph {
    /// Builds turbo's run for `root` on a blocking thread and reads its tasks.
    pub async fn load_graph(
        root: AbsoluteSystemPathBuf,
        options: LoadOptions,
    ) -> Result<LoadedGraph, GraphError> {
        let handle = tokio::runtime::Handle::current();
        tokio::task::spawn_blocking(move || {
            handle.block_on(Self::build_run_graph(root, options))
        })
        .await
        .map_err(|error| GraphError::Join(error.to_string()))?
    }

    /// Hashes with the other walk too, and fails on any difference.
    pub async fn verify_walks(
        &self,
        root: AbsoluteSystemPathBuf,
        options: LoadOptions,
    ) -> Result<(), GraphError> {
        let walk = match options.walk {
            GraphWalk::Shared => GraphWalk::Stock,
            GraphWalk::Stock => GraphWalk::Shared,
        };
        let other =
            Self::load_graph(root, LoadOptions { walk, ..options }).await?;
        self.agree_with(&other.graph)
    }

    /// Fails unless both graphs hold the same tasks with the same hashes.
    pub(super) fn agree_with(&self, other: &Self) -> Result<(), GraphError> {
        let differing = self.differing_keys(other);
        if differing.is_empty() {
            return Ok(());
        }
        let total =
            TaskCount(u32::try_from(differing.len()).unwrap_or(u32::MAX));
        let first =
            CommaList(differing.into_iter().take(FIRST_DIFFERING).collect());
        Err(GraphError::WalksDisagree { first, total })
    }

    /// The tasks the two graphs hash differently, or hold in one only.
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

    /// Every task's hash, where turbo has one.
    pub fn task_hashes(&self) -> impl Iterator<Item = &TaskHash> {
        self.tasks.iter().filter_map(|(_, task)| task.hash.as_ref())
    }

    /// The run and what it holds, built the way `turbo run` builds it.
    async fn build_run_graph(
        root: AbsoluteSystemPathBuf,
        options: LoadOptions,
    ) -> Result<LoadedGraph, GraphError> {
        let cache_root = root.clone();
        let setup = options.to_run_setup(root);
        let selector = RunSelector {
            dry_run: Some(DryRunMode::Json),
            ..RunSelector::default()
        };
        let mut builder =
            RunBuilder::new(setup.builder_input_for(&selector)?, None)?;
        if options.walk == GraphWalk::Shared {
            builder = builder.with_tree_snapshot();
        }
        let signals = SignalHandler::new(futures::stream::pending());
        let building = builder.build(&signals, CommandEventBuilder::new("run"));
        let (run, _analytics) = Box::pin(building).await?;
        let graph = RunReader::new(&run, &options).await?.read_graph()?;
        let cache = RemoteCache::from_run(
            run.run_cache().async_cache().clone(),
            cache_root,
        );
        let packages = PackageDirs::read_package_dirs(&run);
        Ok(LoadedGraph {
            graph,
            cache,
            packages,
        })
    }
}
