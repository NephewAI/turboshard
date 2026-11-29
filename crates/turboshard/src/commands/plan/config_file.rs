//! The config file: read from the workspace, and its variables checked.

use std::path::Path;

use turboshard_plan::CommaList;

use super::error::PlanFailure;
use crate::commands::PlanInputs;
use turboshard_config::{ConfigError, LoadedConfig, SourceText};

/// The config file of a plan.
pub(super) struct ConfigFile;

impl ConfigFile {
    /// The config file, named as errors show it: relative to the workspace.
    pub(super) fn load(
        inputs: &PlanInputs,
        workspace: &Path,
    ) -> Result<LoadedConfig, ConfigError> {
        let name = inputs.config.clone();
        let path = workspace.join(&inputs.config);
        let text = std::fs::read_to_string(path).map_err(|source| {
            ConfigError::Read {
                path: name.clone(),
                source,
            }
        })?;
        LoadedConfig::parse(&name, SourceText::from(text))
    }

    /// Fails when a template reads a variable `vars` doesn't set.
    pub(super) fn check_vars(
        inputs: &PlanInputs,
        loaded: &LoadedConfig,
    ) -> Result<(), PlanFailure> {
        let wanted = loaded.config.user_variables().into_iter();
        let missing: Vec<_> = wanted
            .filter(|name| !inputs.vars.0.contains_key(name))
            .collect();
        if missing.is_empty() {
            return Ok(());
        }
        Err(PlanFailure::MissingVars {
            names: CommaList(missing),
        })
    }
}
