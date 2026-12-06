//! Shared test code for the config's properties.

use serde_json::{Value, json};

use crate::{
    ActionRefError, ConfigError, ConfigSource, LoadedConfig, RawConfig,
};

mod budget;
mod expected_unknown_name;
mod repo_config;
mod sample_case;

pub(crate) use budget::{CaseBudget, CaseCount};
pub use expected_unknown_name::ExpectedUnknownName;
pub use repo_config::RepoConfig;
pub use sample_case::SampleCase;

/// What can go wrong in a property, besides its assertions.
#[derive(Debug, thiserror::Error)]
pub enum CaseError {
    /// YAML in or out.
    #[error(transparent)]
    Yaml(#[from] serde_yaml_ng::Error),
    /// JSON in or out.
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    /// A config that doesn't load.
    #[error(transparent)]
    Config(#[from] ConfigError),
    /// An action that doesn't parse.
    #[error(transparent)]
    Action(#[from] ActionRefError),
    /// A template that doesn't render.
    #[error(transparent)]
    Template(#[from] turboshard_plan::TemplateError),
    /// A report that doesn't render.
    #[error(transparent)]
    Render(#[from] std::fmt::Error),
    /// Something the case expected is missing.
    #[error("the case expected something that isn't there")]
    Missing,
}

/// A valid config with a capability of each kind, a capacity and a step.
pub(crate) fn build_base_config() -> Value {
    json!({
        "version": 1,
        "turbo": { "tasks": ["build"] },
        "pools": {
            "a": { "runs-on": "x", "capacity": { "runner-group": "g" } }
        },
        "profiles": { "p": ["a"] },
        "capabilities": {
            "c": { "steps": [{ "uses": "$/x" }] },
            "s": { "steps": [{ "run": "echo" }] }
        }
    })
}

impl RawConfig {
    /// The config as written, with where its keys and values sit.
    pub(crate) fn index_case(&self) -> Result<ConfigSource, CaseError> {
        let yaml = serde_yaml_ng::to_string(self)?;
        Ok(ConfigSource::index_yaml("c.yml", &yaml)?)
    }

    /// The config as written, and loaded; none when its names don't resolve.
    pub(crate) fn load_case(&self) -> Result<Option<LoadedConfig>, CaseError> {
        let yaml = serde_yaml_ng::to_string(self)?;
        Ok(LoadedConfig::parse_config_text("c.yml", &yaml).ok())
    }
}
