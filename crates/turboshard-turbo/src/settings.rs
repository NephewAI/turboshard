//! What turbo's config resolves, and the run builder's input.

use std::collections::HashMap;
use std::ffi::OsString;

use turbopath::AbsoluteSystemPathBuf;
use turborepo_config::{
    ConfigurationFileInputs, ConfigurationOptions, TurborepoConfigBuilder,
};
use turborepo_run::RunBuilderInput;
use turborepo_run_opts::{ExecutionSelector, Opts, RunSelector};
use turborepo_types::UIMode;
use turborepo_ui::ColorConfig;

use crate::graph::GraphError;
use crate::version::LINKED;

/// The `TURBO_*` values turbo's config resolves its remote cache from.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TurboSettings(Vec<(String, String)>);

impl TurboSettings {
    /// The variable that names the affected base.
    const SCM_BASE: &'static str = "TURBO_SCM_BASE";

    /// The `TURBO_*` variables turbo's config reads that turboshard passes on.
    pub const NAMES: &'static [&'static str] = &[
        "TURBO_API",
        "TURBO_TEAMID",
        "TURBO_TEAM",
        "TURBO_TOKEN",
        Self::SCM_BASE,
    ];

    /// Settings from given variables, as tests build them.
    pub fn from_pairs(
        pairs: impl IntoIterator<Item = (String, String)>,
    ) -> Self {
        Self(pairs.into_iter().collect())
    }

    /// The affected base from `TURBO_SCM_BASE`, unless it is unset or empty.
    #[must_use]
    pub fn scm_base(&self) -> Option<&str> {
        self.0
            .iter()
            .find(|(name, _)| name.as_str() == Self::SCM_BASE)
            .map(|(_, value)| value.as_str())
            .filter(|value| !value.is_empty())
    }

    /// The variables with lowercased names, as turbo's config reads them.
    fn lowercase_keys(&self) -> HashMap<OsString, OsString> {
        let lower = |(name, value): &(String, String)| {
            let name = name.as_str().to_ascii_lowercase();
            (OsString::from(name), OsString::from(value.as_str()))
        };
        self.0.iter().map(lower).collect()
    }
}

/// How a run is built: what turbo's `turbo run` flags would say.
#[derive(Debug, Clone)]
pub(crate) struct RunSetup {
    /// The repository.
    pub(crate) root: AbsoluteSystemPathBuf,
    /// The values turbo's config resolves from.
    pub(crate) settings: TurboSettings,
    /// The config layer above the environment.
    pub(crate) layer: ConfigurationOptions,
    /// The tasks and scope.
    pub(crate) selector: ExecutionSelector,
}

impl RunSetup {
    /// A setup for `root` that streams output and needs a package manager.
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

    /// The builder input for a plain run.
    pub(crate) fn builder_input(&self) -> Result<RunBuilderInput, GraphError> {
        self.builder_input_for(&RunSelector::default())
    }

    /// Turbo's run builder input, resolved the way `turbo run` resolves it.
    pub(crate) fn builder_input_for(
        &self,
        run_selector: &RunSelector,
    ) -> Result<RunBuilderInput, GraphError> {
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
            version: LINKED,
            api_auth,
            managed_environment: None,
        })
    }
}

#[cfg(test)]
mod tests;
