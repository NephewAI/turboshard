//! Turbo's run for the config's tasks, built in process, and what it knows of each task.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;

use turbopath::AbsoluteSystemPathBuf;
use turborepo_query_api::{QueryRun, QueryTaskHash, QueryTaskId};
use turborepo_repository::{
    native_tasks::NativeTaskExecution,
    package_graph::{PackageName as TurboPackage, PackageTaskContext},
};
use turborepo_run::{Run, builder::RunBuilder};
use turborepo_run_opts::{ExecutionSelector, RunSelector};
use turborepo_signals::SignalHandler;
use turborepo_telemetry::events::command::CommandEventBuilder;
use turborepo_types::{DryRunMode, TaskCommandOverride, TaskDefinition};
use turboshard_plan::{
    Cacheable, EnvVar, HashReason, List, Listing, PackageName, Scope, Script,
    Tag, Task, TaskCount, TaskHash, TaskKey, TaskName,
};

use crate::environment::GitRef;
use crate::exit::{Classified, Exit};
use crate::turbo::cache::RemoteCache;
use crate::turbo::settings::{RunSetup, TurboSettings};

text_type!(
    /// A task as the config lists it: `check` or `pkg#check`.
    RequestedTask
);

text_type!(
    /// What turbo or the runtime said when it failed.
    Said
);

/// Which walk answers the input globs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Walk {
    /// The fork's shared walk, which hashes the tree once.
    Shared,
    /// Turbo's own disk walk, as `turbo run` does.
    Stock,
}

/// Whether turbo insists on a recognised package manager and its lockfile.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum PackageManagerCheck {
    /// As `turbo run` does.
    #[default]
    Required,
    /// `--dangerously-disable-package-manager-check`, for the parity corpus.
    Skipped,
}

/// What to build.
#[derive(Debug, Clone)]
pub struct LoadOptions {
    /// The tasks the config lists, as `turbo run` takes them.
    pub tasks: Vec<RequestedTask>,
    /// Which walk answers the input globs.
    pub walk: Walk,
    /// The base of the affected scope; every task is affected without one.
    pub affected_base: Option<GitRef>,
    /// The `TURBO_*` values turbo's config resolves its remote cache from.
    pub settings: TurboSettings,
    /// Whether the package manager check applies.
    pub package_manager: PackageManagerCheck,
}

impl LoadOptions {
    /// The run setup for `root`: the tasks, and the affected base as turbo's scm base.
    fn setup(&self, root: AbsoluteSystemPathBuf) -> RunSetup {
        let tasks = self.tasks.iter().map(|task| task.as_ref().to_owned());
        let selector = ExecutionSelector {
            tasks: tasks.collect(),
            affected: self.affected_base.is_some(),
            ..ExecutionSelector::default()
        };
        let mut setup = RunSetup::new(root, self.settings.clone(), selector);
        let base = self.affected_base.as_ref();
        setup.layer.scm_base = base.map(|base| base.as_ref().to_owned());
        let skipped = self.package_manager == PackageManagerCheck::Skipped;
        setup.layer.allow_no_package_manager = skipped.then_some(true);
        setup
    }
}

/// Why the run could not be built or read.
#[derive(Debug, thiserror::Error)]
pub enum GraphError {
    /// Turbo's configuration did not resolve.
    #[error("turbo config: {0}")]
    Config(Box<turborepo_config::Error>),
    /// The run options did not resolve.
    #[error("turbo options: {0}")]
    Opts(Box<turborepo_run_opts::Error>),
    /// The run builder failed.
    #[error("turbo run: {0}")]
    Run(Box<turborepo_run::Error>),
    /// Turbo's query layer failed.
    #[error("turbo query: {0}")]
    Query(Box<turborepo_query_api::Error>),
    /// The affected scope could not be computed.
    #[error("turbo's affected scope: {0}")]
    Affected(Said),
    /// A task of the run has no definition.
    #[error("turbo has no definition for {0}")]
    MissingDefinition(TaskKey),
    /// The blocking thread died.
    #[error("the graph thread failed: {0}")]
    Join(Said),
    /// The stock and shared walks hash differently.
    #[error(
        "the stock and shared walks disagree on {total} task(s), first {first}"
    )]
    WalksDisagree {
        /// The first tasks that differ.
        first: List<TaskKey>,
        /// How many differ.
        total: TaskCount,
    },
}

/// Wraps turbo's error types in boxes.
macro_rules! from_turbo {
    ($($error:ty => $variant:ident),*) => {$(
        impl From<$error> for GraphError {
            fn from(error: $error) -> Self {
                Self::$variant(Box::new(error))
            }
        }
    )*};
}

from_turbo!(
    turborepo_config::Error => Config,
    turborepo_run_opts::Error => Opts,
    turborepo_run::Error => Run,
    turborepo_query_api::Error => Query
);

impl Classified for GraphError {
    fn exit(&self) -> Exit {
        Exit::Turbo
    }
}

/// Every task of the run, as the planner takes them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Graph {
    /// The tasks by id.
    pub tasks: BTreeMap<TaskKey, Task>,
}

/// A loaded graph, and the remote cache turbo's run builder made for it.
#[derive(Debug)]
pub struct Loaded {
    /// The tasks.
    pub graph: Graph,
    /// The cache from `TURBO_TOKEN`, `TURBO_TEAMID` and `TURBO_API`.
    pub cache: RemoteCache,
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
    fn agree_with(&self, other: &Self) -> Result<(), GraphError> {
        let differing = self.differing(other);
        if differing.is_empty() {
            return Ok(());
        }
        let total =
            TaskCount(u32::try_from(differing.len()).unwrap_or(u32::MAX));
        let first = List(differing.into_iter().take(FIRST_DIFFERING).collect());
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
        Ok(Loaded { graph, cache })
    }
}

/// Differing tasks a walk disagreement names.
const FIRST_DIFFERING: usize = 5;

/// Reads a built run's tasks.
struct Reader<'a> {
    /// The run.
    run: &'a Run,
    /// Every task's hash.
    hashes: Arc<HashMap<QueryTaskId, QueryTaskHash>>,
    /// The names the config lists.
    listed: BTreeSet<String>,
    /// The packages in the affected scope, when there is a base.
    affected: Option<BTreeSet<String>>,
}

/// One task of the run, with what turbo holds for it.
struct Reading<'a, 'r> {
    /// The reader.
    reader: &'r Reader<'a>,
    /// The task's id in turbo's query layer.
    id: &'r QueryTaskId,
    /// Its definition.
    definition: &'r TaskDefinition,
    /// Its package.
    package: TurboPackage,
}

impl<'a> Reader<'a> {
    /// Hashes the run and resolves its affected scope.
    async fn new(
        run: &'a Run,
        options: &LoadOptions,
    ) -> Result<Self, GraphError> {
        let hashes = run.task_hashes().await?;
        let affected = options
            .affected_base
            .as_ref()
            .map(|base| Self::affected(run, base))
            .transpose()?;
        let listed = options
            .tasks
            .iter()
            .map(|task| task.as_ref().to_owned())
            .collect();
        Ok(Self {
            run,
            hashes,
            listed,
            affected,
        })
    }

    /// The packages affected since `base`.
    fn affected(
        run: &Run,
        base: &GitRef,
    ) -> Result<BTreeSet<String>, GraphError> {
        let packages = run
            .calculate_affected_packages(Some(base.as_ref().to_owned()), None)
            .map_err(|error| {
                GraphError::Affected(Said::from(error.to_string()))
            })?;
        Ok(packages.keys().map(ToString::to_string).collect())
    }

    /// The graph of every task in the run.
    fn graph(&self) -> Result<Graph, GraphError> {
        let mut tasks = BTreeMap::new();
        for id in self.run.task_ids() {
            let key = Self::key(&id);
            let definition = self
                .run
                .task_definition(&id)
                .ok_or_else(|| GraphError::MissingDefinition(key.clone()))?;
            let package = TurboPackage::from(id.package.as_str());
            let reading = Reading {
                reader: self,
                id: &id,
                definition,
                package,
            };
            tasks.insert(key, reading.task());
        }
        Ok(Graph { tasks })
    }

    /// The planner's id for turbo's.
    fn key(id: &QueryTaskId) -> TaskKey {
        TaskKey {
            package: PackageName::from(id.package.as_str()),
            task: TaskName::from(id.task.as_str()),
        }
    }
}

impl Reading<'_, '_> {
    /// The planner's view of the task.
    fn task(&self) -> Task {
        let hash = self.reader.hashes.get(self.id);
        Task {
            hash: hash.and_then(|hash| hash.hash.clone()).map(TaskHash::from),
            hash_reason: hash
                .and_then(|hash| hash.hash_reason.clone())
                .map(HashReason::from),
            deps: self.deps(),
            tags: self.tags(),
            package_tags: self.package_tags(),
            cacheable: self.cacheable(),
            script: self.script(),
            listing: self.listing(),
            scope: self.scope(),
            pass_through_env: self.pass_through_env(),
        }
    }

    /// The tasks it waits for.
    fn deps(&self) -> Vec<TaskKey> {
        let deps = self.reader.run.task_dependencies(self.id);
        deps.iter().map(Reader::key).collect()
    }

    /// Its own tags, after `$TURBO_EXTENDS$`.
    fn tags(&self) -> Vec<Tag> {
        self.definition
            .tags
            .iter()
            .cloned()
            .map(Tag::from)
            .collect()
    }

    /// Its package's tags.
    fn package_tags(&self) -> Vec<Tag> {
        let tags = self.reader.run.package_tags(&self.package);
        tags.into_iter().map(Tag::from).collect()
    }

    /// Whether outputs are cached.
    fn cacheable(&self) -> Cacheable {
        if self.definition.cache {
            Cacheable::Cached
        } else {
            Cacheable::Uncached
        }
    }

    /// The variables it passes through.
    fn pass_through_env(&self) -> Vec<EnvVar> {
        let names = self.definition.pass_through_env.iter().flatten();
        names.cloned().map(EnvVar::from).collect()
    }

    /// Whether the config names the task.
    fn listing(&self) -> Listing {
        let (package, task) = (&self.id.package, &self.id.task);
        let listed = &self.reader.listed;
        if listed.contains(task)
            || listed.contains(&format!("{package}#{task}"))
        {
            Listing::Listed
        } else {
            Listing::Unlisted
        }
    }

    /// Whether the task's package is in the affected scope.
    fn scope(&self) -> Scope {
        match &self.reader.affected {
            Some(packages) if !packages.contains(&self.id.package) => {
                Scope::Unaffected
            }
            _ => Scope::Affected,
        }
    }

    /// The same test the dry run's `command` field makes.
    fn script(&self) -> Script {
        let context: Option<PackageTaskContext<'_>> = self
            .reader
            .run
            .pkg_dep_graph()
            .package_task_context(&self.package);
        let native = context.and_then(|context| {
            context.native_tasks().get(&self.id.task).map(|native| {
                !matches!(native.execution(), NativeTaskExecution::Aggregate(_))
                    && native.display().is_some()
            })
        });
        let scripted = match &self.definition.command {
            Some(TaskCommandOverride::Argv(_)) => true,
            Some(TaskCommandOverride::OptOut) => false,
            None => native.unwrap_or(false),
        };
        if scripted {
            Script::Present
        } else {
            Script::Absent
        }
    }
}

#[cfg(test)]
mod tests;
