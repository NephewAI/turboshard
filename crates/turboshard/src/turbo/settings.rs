//! What turbo's config resolves, built from values passed in, and the run builder's input.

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

use crate::environment::{Environment, VarName, VarValue};
use crate::turbo::graph::GraphError;
use crate::turbo::version::LINKED;

/// The `TURBO_*` variables turbo's config reads that turboshard passes on.
const NAMES: [&str; 4] =
    ["TURBO_API", "TURBO_TEAMID", "TURBO_TEAM", "TURBO_TOKEN"];

/// The `TURBO_*` values turbo's config resolves its remote cache from.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TurboSettings(Vec<(VarName, VarValue)>);

impl TurboSettings {
    /// The `TURBO_API`, `TURBO_TEAMID`, `TURBO_TEAM` and `TURBO_TOKEN` the environment holds.
    #[must_use]
    pub fn from_environment(environment: &Environment) -> Self {
        let given = NAMES.into_iter().filter_map(|name| {
            let name = VarName::from(name);
            let value = environment.secret(&name)?;
            Some((name, VarValue::from(value.as_ref())))
        });
        Self(given.collect())
    }

    /// Settings from given variables, as tests build them.
    pub fn from_pairs(
        pairs: impl IntoIterator<Item = (VarName, VarValue)>,
    ) -> Self {
        Self(pairs.into_iter().collect())
    }

    /// The variables with lowercased names, as turbo's config reads them.
    fn lowercased(&self) -> HashMap<OsString, OsString> {
        let lower = |(name, value): &(VarName, VarValue)| {
            let name = name.as_ref().to_ascii_lowercase();
            (OsString::from(name), OsString::from(value.as_ref()))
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
    /// A setup for `root` that streams output, with no daemon and the package manager required.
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
    pub(crate) fn input(&self) -> Result<RunBuilderInput, GraphError> {
        self.input_for(&RunSelector::default())
    }

    /// Turbo's run builder input, resolved the way `turbo run` resolves it.
    pub(crate) fn input_for(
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
            .build_with_inputs(self.settings.lowercased(), files)?;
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
