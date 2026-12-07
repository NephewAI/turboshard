//! The setup that turns settings into the input of turbo's run builder.

use turbopath::AbsoluteSystemPathBuf;
use turborepo_config::{
    ConfigurationFileInputs, ConfigurationOptions, TurborepoConfigBuilder,
};
use turborepo_run::RunBuilderInput;
use turborepo_run_opts::{ExecutionSelector, Opts, RunSelector};
use turborepo_types::UIMode;
use turborepo_ui::ColorConfig;

use super::TurboSettings;
use crate::TurboError;
use crate::version::LINKED_VERSION;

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
