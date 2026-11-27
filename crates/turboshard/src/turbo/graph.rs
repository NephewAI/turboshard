//! Turbo's run for a list of tasks, built in process, and what it knows of each.

use std::{collections::HashMap, ffi::OsString};

use turbopath::AbsoluteSystemPathBuf;
use turborepo_cache::AsyncCache;
use turborepo_config::{
    ConfigurationFileInputs, ConfigurationOptions, TurborepoConfigBuilder,
};
use turborepo_query_api::{QueryRun, QueryTaskId};
use turborepo_repository::{
    native_tasks::NativeTaskExecution,
    package_graph::{PackageName, PackageTaskContext},
};
use turborepo_run::{RunBuilderInput, builder::RunBuilder};
use turborepo_run_opts::{ExecutionSelector, Opts, RunSelector};
use turborepo_signals::SignalHandler;
use turborepo_task_id::TaskId;
use turborepo_telemetry::events::command::CommandEventBuilder;
use turborepo_types::{TaskCommandOverride, TaskDefinition, UIMode};
use turborepo_ui::ColorConfig;

/// The turbo version this build links.
pub const LINKED_TURBO: &str = "2.11.13";

/// Declares a newtype around the text turbo reports.
macro_rules! text_newtype {
    ($(#[$meta:meta])* $name:ident) => {
        $(#[$meta])*
        #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name(String);

        impl $name {
            /// The text.
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl From<String> for $name {
            fn from(text: String) -> Self {
                Self(text)
            }
        }
    };
}

text_newtype!(
    /// A package's name as turbo spells it.
    PackageLabel
);
text_newtype!(
    /// A task or package tag.
    Tag
);

impl Tag {
    /// Wraps each of `tags`.
    fn all(tags: Vec<String>) -> Vec<Tag> {
        tags.into_iter().map(Tag::from).collect()
    }
}
text_newtype!(
    /// A task's hash.
    TaskHash
);
text_newtype!(
    /// Why a task's hash waits until execution.
    HashReason
);
text_newtype!(
    /// An environment variable name in a task's `passThroughEnv`.
    EnvName
);
text_newtype!(
    /// A task as the command line names it: `check` or `pkg#check`.
    RequestedTask
);
text_newtype!(
    /// A git ref that `--affected` compares against.
    GitRef
);

/// Whether a task runs a script.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Script {
    /// A package.json script or a command override runs.
    Scripted,
    /// A group: no script behind the task.
    Scriptless,
}

/// Whether turbo caches a task's outputs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cacheability {
    /// Outputs are cached.
    Cached,
    /// `cache: false`.
    Uncached,
}

impl Cacheability {
    /// Whether `definition` caches its outputs.
    fn of(definition: &TaskDefinition) -> Self {
        if definition.cache {
            Self::Cached
        } else {
            Self::Uncached
        }
    }
}

/// Which walk answers the input globs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Walk {
    /// The shared walk of the fork's patch.
    Shared,
    /// Turbo's own disk walk, as `turbo run` does.
    Stock,
}

/// Everything turbo's config resolves from the environment, passed in.
#[derive(Debug, Clone, Default)]
pub struct ConfigEnvironment(pub Vec<(OsString, OsString)>);

/// Where turbo keeps its global config and credentials.
#[derive(Debug, Clone)]
pub struct ConfigFiles {
    /// The global config file.
    pub global_config: AbsoluteSystemPathBuf,
    /// The global auth file.
    pub global_auth: AbsoluteSystemPathBuf,
}

/// Whether turbo insists on a recognised package manager and its lockfile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PackageManagerCheck {
    /// As `turbo run` does.
    Required,
    /// `--dangerously-disable-package-manager-check`.
    Skipped,
}

/// What to build.
#[derive(Debug, Clone)]
pub struct LoadOptions {
    /// The tasks to run, as `turbo run` takes them.
    pub tasks: Vec<RequestedTask>,
    /// Which walk answers the input globs.
    pub walk: Walk,
    /// Limit the run to what changed since this ref, as `--affected` does.
    pub affected_base: Option<GitRef>,
    /// The environment turbo's config resolves `TURBO_TOKEN` and the rest from.
    pub environment: ConfigEnvironment,
    /// Turbo's global config files.
    pub files: ConfigFiles,
    /// Whether the package manager check applies.
    pub package_manager: PackageManagerCheck,
}

impl ConfigEnvironment {
    /// The variables with lowercased names, as turbo's config reads them.
    fn lowercased(&self) -> HashMap<OsString, OsString> {
        self.0
            .iter()
            .map(|(key, value)| (key.to_ascii_lowercase(), value.clone()))
            .collect()
    }
}

impl ConfigFiles {
    /// The inputs turbo's config resolution takes.
    fn inputs(&self) -> ConfigurationFileInputs {
        ConfigurationFileInputs {
            global_config_path: self.global_config.clone(),
            global_auth_path: self.global_auth.clone(),
            legacy_auth_path: None,
        }
    }
}

impl LoadOptions {
    /// The config layer these options stand for, above the environment.
    fn overrides(&self) -> ConfigurationOptions {
        ConfigurationOptions {
            ui: Some(UIMode::Stream),
            daemon: Some(false),
            allow_no_package_manager: (self.package_manager
                == PackageManagerCheck::Skipped)
                .then_some(true),
            scm_base: self
                .affected_base
                .as_ref()
                .map(|base| base.as_str().to_owned()),
            ..ConfigurationOptions::default()
        }
    }

    /// The run's tasks and scope, as `turbo run`'s arguments give them.
    fn selector(&self) -> ExecutionSelector {
        ExecutionSelector {
            tasks: self
                .tasks
                .iter()
                .map(|task| task.as_str().to_owned())
                .collect(),
            affected: self.affected_base.is_some(),
            ..ExecutionSelector::default()
        }
    }
}

/// What turbo knows of one task.
#[derive(Debug, Clone)]
pub struct ProbeTask {
    /// The task's id.
    pub id: TaskId<'static>,
    /// The package the task belongs to.
    pub package: PackageLabel,
    /// The task's tags, after `$TURBO_EXTENDS$`.
    pub task_tags: Vec<Tag>,
    /// The package's tags.
    pub package_tags: Vec<Tag>,
    /// The task's hash, unless it waits until execution.
    pub hash: Option<TaskHash>,
    /// Why the hash waits.
    pub hash_reason: Option<HashReason>,
    /// The tasks this one waits for.
    pub dependencies: Vec<TaskId<'static>>,
    /// Whether a script is behind the task.
    pub script: Script,
    /// Whether outputs are cached.
    pub cacheability: Cacheability,
    /// The task's `passThroughEnv`, when it sets one.
    pub pass_through_env: Option<Vec<EnvName>>,
}

/// A built run's tasks, and the cache turbo's run builder set up.
pub struct Probe {
    /// Every task of the run, sorted by id.
    pub tasks: Vec<ProbeTask>,
    /// The cache from `TURBO_TOKEN`, `TURBO_TEAMID` and `TURBO_API`.
    pub cache: AsyncCache,
}

/// Why the run could not be built.
#[derive(Debug, thiserror::Error)]
pub enum GraphError {
    /// Turbo's configuration did not resolve.
    #[error("turbo config: {0}")]
    Config(#[from] turborepo_config::Error),
    /// The run options did not resolve.
    #[error("turbo options: {0}")]
    Opts(#[from] turborepo_run_opts::Error),
    /// The run builder or the run failed.
    #[error("turbo run: {0}")]
    Run(#[from] turborepo_run::Error),
    /// Turbo's query layer failed.
    #[error("turbo query: {0}")]
    Query(#[from] turborepo_query_api::Error),
    /// A task of the run has no definition.
    #[error("no definition for {0}")]
    MissingDefinition(String),
}

impl Probe {
    /// Builds turbo's run for `root` and reads every task from it.
    pub async fn load(
        root: AbsoluteSystemPathBuf,
        options: LoadOptions,
    ) -> Result<Self, GraphError> {
        let input = Self::input(&root, &options)?;
        let signals = SignalHandler::new(futures::stream::pending());
        let mut builder = RunBuilder::new(input, None)?;
        if options.walk == Walk::Shared {
            builder = builder.with_tree_snapshot();
        }
        let (run, _analytics) = builder
            .build(&signals, CommandEventBuilder::new("run"))
            .await?;
        let hashes = run.task_hashes().await?;
        let mut tasks = Vec::new();
        for id in run.task_ids() {
            let definition = run
                .task_definition(&id)
                .ok_or_else(|| GraphError::MissingDefinition(id.to_string()))?;
            let hash = hashes.get(&id).cloned().unwrap_or_default();
            tasks.push(Self::task(&run, &id, definition, hash));
        }
        tasks.sort_by(|a, b| a.id.cmp(&b.id));
        Ok(Self {
            tasks,
            cache: run.run_cache().async_cache().clone(),
        })
    }

    /// Turbo's run builder input, resolved the way `turbo run` resolves it.
    fn input(
        root: &AbsoluteSystemPathBuf,
        options: &LoadOptions,
    ) -> Result<RunBuilderInput, GraphError> {
        let config = TurborepoConfigBuilder::new(root)
            .with_override_config(options.overrides())
            .build_with_inputs(
                options.environment.lowercased(),
                options.files.inputs(),
            )?;
        let opts = Opts::new(
            root,
            &RunSelector::default(),
            &options.selector(),
            config,
        )?;
        let api_auth = opts.api_client_opts.token.clone().map(|token| {
            turborepo_api_client::APIAuth {
                team_id: opts.api_client_opts.team_id.clone(),
                team_slug: opts.api_client_opts.team_slug.clone(),
                token,
            }
        });
        Ok(RunBuilderInput {
            repo_root: root.clone(),
            color_config: ColorConfig::new(true),
            opts,
            version: LINKED_TURBO,
            api_auth,
            managed_environment: None,
        })
    }

    /// One task of the run, read from turbo.
    fn task(
        run: &turborepo_run::Run,
        id: &QueryTaskId,
        definition: &TaskDefinition,
        hash: turborepo_query_api::QueryTaskHash,
    ) -> ProbeTask {
        let package = PackageName::from(id.package.as_str());
        ProbeTask {
            id: TaskId::new(&id.package, &id.task).into_owned(),
            package: PackageLabel::from(id.package.clone()),
            task_tags: Tag::all(definition.tags.clone()),
            package_tags: Tag::all(run.package_tags(&package)),
            hash: hash.hash.map(TaskHash::from),
            hash_reason: hash.hash_reason.map(HashReason::from),
            dependencies: run
                .task_dependencies(id)
                .iter()
                .map(|dependency| {
                    TaskId::new(&dependency.package, &dependency.task)
                        .into_owned()
                })
                .collect(),
            script: Self::script(
                run.pkg_dep_graph().package_task_context(&package),
                definition,
                &id.task,
            ),
            cacheability: Cacheability::of(definition),
            pass_through_env: definition
                .pass_through_env
                .clone()
                .map(|names| names.into_iter().map(EnvName::from).collect()),
        }
    }

    /// The same test the dry run's `command` field makes.
    fn script(
        context: Option<PackageTaskContext<'_>>,
        definition: &TaskDefinition,
        task: &str,
    ) -> Script {
        let scripted = match &definition.command {
            Some(TaskCommandOverride::Argv(_)) => true,
            Some(TaskCommandOverride::OptOut) => false,
            None => context
                .and_then(|context| {
                    context.native_tasks().get(task).map(|native| {
                        !matches!(
                            native.execution(),
                            NativeTaskExecution::Aggregate(_)
                        ) && native.display().is_some()
                    })
                })
                .unwrap_or(false),
        };
        if scripted {
            Script::Scripted
        } else {
            Script::Scriptless
        }
    }
}

impl std::fmt::Debug for Probe {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Probe")
            .field("tasks", &self.tasks)
            .finish_non_exhaustive()
    }
}
