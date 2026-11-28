//! Every task of the run, as the planner takes them.

use std::collections::{BTreeMap, BTreeSet};

use bolero_generator::{TypeGenerator, produce};
use turbopath::AbsoluteSystemPathBuf;
use turborepo_run::builder::RunBuilder;
use turborepo_run_opts::RunSelector;
use turborepo_signals::SignalHandler;
use turborepo_telemetry::events::command::CommandEventBuilder;
use turborepo_types::DryRunMode;
use turboshard_plan::{CommaList, TaskCount, TaskHash, TaskKey, TurboTask};

use super::reader::Reader;
use super::{GraphError, LoadOptions, Loaded, PackageDirs, Said, Walk};
use crate::turbo::cache::RemoteCache;

/// Differing tasks a walk disagreement names.
const FIRST_DIFFERING: usize = 5;

/// Every task of the run, as the planner takes them.
#[derive(Debug, Clone, Default, PartialEq, Eq, TypeGenerator)]
pub struct Graph {
    /// The tasks by id.
    #[generator(produce::<BTreeMap<_, _>>().with().len(0usize..=8))]
    pub tasks: BTreeMap<TaskKey, TurboTask>,
}

impl Graph {
    /// Builds turbo's run for `root` on a blocking thread and reads its tasks.
    pub async fn load(
        root: AbsoluteSystemPathBuf,
        options: LoadOptions,
    ) -> Result<Loaded, GraphError> {
        let handle = tokio::runtime::Handle::current();
        tokio::task::spawn_blocking(move || {
            handle.block_on(Self::build(root, options))
        })
        .await
        .map_err(|error| GraphError::Join(Said::from(error.to_string())))?
    }

    /// Hashes with the other walk too, and fails on any difference.
    pub async fn verify(
        &self,
        root: AbsoluteSystemPathBuf,
        options: LoadOptions,
    ) -> Result<(), GraphError> {
        let walk = match options.walk {
            Walk::Shared => Walk::Stock,
            Walk::Stock => Walk::Shared,
        };
        let other = Self::load(root, LoadOptions { walk, ..options }).await?;
        self.agree_with(&other.graph)
    }

    /// Fails unless both graphs hold the same tasks with the same hashes.
    pub(super) fn agree_with(&self, other: &Self) -> Result<(), GraphError> {
        let differing = self.differing(other);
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
    fn differing(&self, other: &Self) -> Vec<TaskKey> {
        let keys: BTreeSet<&TaskKey> =
            self.tasks.keys().chain(other.tasks.keys()).collect();
        let hash = |graph: &Self, key: &TaskKey| {
            graph.tasks.get(key).map(|task| task.hash.clone())
        };
        let differs = |key: &&TaskKey| hash(self, key) != hash(other, key);
        keys.into_iter().filter(differs).cloned().collect()
    }

    /// Every task's hash, where turbo has one.
    pub fn hashes(&self) -> impl Iterator<Item = &TaskHash> {
        self.tasks.values().filter_map(|task| task.hash.as_ref())
    }

    /// The run and what it holds, built the way `turbo run` builds it.
    async fn build(
        root: AbsoluteSystemPathBuf,
        options: LoadOptions,
    ) -> Result<Loaded, GraphError> {
        let cache_root = root.clone();
        let setup = options.setup(root);
        let selector = RunSelector {
            dry_run: Some(DryRunMode::Json),
            ..RunSelector::default()
        };
        let mut builder = RunBuilder::new(setup.input_for(&selector)?, None)?;
        if options.walk == Walk::Shared {
            builder = builder.with_tree_snapshot();
        }
        let signals = SignalHandler::new(futures::stream::pending());
        let building = builder.build(&signals, CommandEventBuilder::new("run"));
        let (run, _analytics) = Box::pin(building).await?;
        let graph = Reader::new(&run, &options).await?.graph()?;
        let cache = RemoteCache::from_run(
            run.run_cache().async_cache().clone(),
            cache_root,
        );
        let packages = PackageDirs::read(&run);
        Ok(Loaded {
            graph,
            cache,
            packages,
        })
    }
}
