//! The setup that turns settings into the input of turbo's run builder.

use turbopath::AbsoluteSystemPathBuf;
use turborepo_config::{
    ConfigurationFileInputs, ConfigurationOptions, TurborepoConfigBuilder,
};
use turborepo_run::RunBuilderInput;
use turborepo_run_opts::{ExecutionSelector, Opts, RunSelector};
use turborepo_types::{ContinueMode, UIMode};
use turborepo_ui::ColorConfig;

use turboshard_plan::{CacheForce, MatrixEntry};

use super::TurboSettings;
use crate::LINKED_VERSION;
use crate::TurboError;
use crate::shard::ShardOptions;

/// The inputs for building a run, equal to what `turbo run` flags and
/// environment would say.
#[derive(Debug, Clone)]
pub(crate) struct RunSetup {
    /// The repository root.
    pub(crate) root: AbsoluteSystemPathBuf,
    /// The `TURBO_*` values that turbo's config resolves from.
    pub(crate) settings: TurboSettings,
    /// The config layer that overrides the environment.
    pub(crate) layer: ConfigurationOptions,
    /// The tasks to run and the scope that selects them.
    pub(crate) selector: ExecutionSelector,
}

impl RunSetup {
    /// Creates a setup for `root` that streams output and requires a package
    /// manager.
    pub(crate) fn new(
        root: AbsoluteSystemPathBuf,
        settings: TurboSettings,
        selector: ExecutionSelector,
    ) -> Self {
        let layer = ConfigurationOptions {
            ui: Some(UIMode::Stream),
            ..ConfigurationOptions::default()
        };
        Self {
            root,
            settings,
            layer,
            selector,
        }
    }

    /// Creates the setup of a shard's run in `root`: exactly the entry's tasks,
    /// at the entry's concurrency, with run summaries on and the options'
    /// settings and force flag.
    pub(crate) fn for_shard(
        root: AbsoluteSystemPathBuf,
        entry: &MatrixEntry,
        options: &ShardOptions,
    ) -> Self {
        let continue_execution = options
            .failure_listener
            .as_ref()
            .map_or(ContinueMode::DependenciesSuccessful, |_| {
                ContinueMode::Never
            });
        let selector = ExecutionSelector {
            tasks: entry.tasks.iter().map(|task| task.id.to_string()).collect(),
            continue_execution,
            ..ExecutionSelector::default()
        };
        let mut setup = Self::new(root, options.settings.clone(), selector);
        let concurrency = u8::from(entry.concurrency).to_string();
        setup.layer.concurrency = Some(concurrency);
        setup.layer.run_summary = Some(true);
        setup.layer.force = (options.force == CacheForce::On).then_some(true);
        setup
    }

    /// Returns the builder input for a run with default selection flags.
    pub(crate) fn builder_input(&self) -> Result<RunBuilderInput, TurboError> {
        self.builder_input_for(&RunSelector::default())
    }

    /// Resolves turbo's run builder input for `run_selector` the way `turbo
    /// run` resolves it.
    pub(crate) fn builder_input_for(
        &self,
        run_selector: &RunSelector,
    ) -> Result<RunBuilderInput, TurboError> {
        let files = ConfigurationFileInputs {
            global_config_path: self.root.join_component(".no-global-config"),
            global_auth_path: self.root.join_component(".no-global-auth"),
            legacy_auth_path: None,
        };
        let config = TurborepoConfigBuilder::new(&self.root)
            .with_override_config(self.layer.clone())
            .build_with_inputs(self.settings.lowercase_keys(), files)?;
        let opts = Opts::new(&self.root, run_selector, &self.selector, config)?;
        let api_auth = opts.api_client_opts.token.clone().map(|token| {
            turborepo_api_client::APIAuth {
                team_id: opts.api_client_opts.team_id.clone(),
                team_slug: opts.api_client_opts.team_slug.clone(),
                token,
            }
        });
        Ok(RunBuilderInput {
            repo_root: self.root.clone(),
            color_config: ColorConfig::new(true),
            opts,
            version: LINKED_VERSION,
            api_auth,
            managed_environment: None,
        })
    }
}

/// Tells whether the run's cache has a remote store: credentials, and remote
/// reads or writes not switched off.
pub(crate) fn has_remote_store(input: &RunBuilderInput) -> bool {
    input.api_auth.is_some() && input.opts.cache_opts.cache.remote.should_use()
}
