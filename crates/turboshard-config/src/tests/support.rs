//! The shared helpers, error type and base config that the config's property
//! tests use.

use serde_json::{Value, json};

use crate::{ConfigError, ConfigSource, LoadedConfig, RawConfig};

mod name_checks;
mod repo_config;
mod sample_case;

pub use repo_config::RepoConfig;
pub use sample_case::SampleCase;

/// # Test Case Error
///
/// The failures that a property test can hit apart from a failed assertion.
#[derive(Debug, thiserror::Error)]
pub enum CaseError {
    /// YAML failed to serialize or deserialize.
    #[error(transparent)]
    Yaml(#[from] serde_yaml_ng::Error),
    /// JSON failed to serialize or deserialize.
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    /// A config failed to load.
    #[error(transparent)]
    Config(#[from] ConfigError),
    /// A template failed to render.
    #[error(transparent)]
    Template(#[from] turboshard_plan::PlanError),
    /// An error report failed to render.
    #[error(transparent)]
    Render(#[from] std::fmt::Error),
    /// Something that the test case expected is missing.
    #[error("the case expected something that isn't there")]
    Missing,
}

/// Builds a valid config as JSON. It has a pool with a capacity, a profile,
/// and two capabilities, one with a `uses` step and one with a `run` step.
pub(crate) fn build_base_config() -> Value {
    json!({
        "tasks": ["build"],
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
    /// Serializes the config to YAML and indexes where its keys and values sit.
    pub(crate) fn index_case(&self) -> Result<ConfigSource, CaseError> {
        let yaml = serde_yaml_ng::to_string(self)?;
        Ok(ConfigSource::index_yaml("c.yml", &yaml)?)
    }

    /// Serializes the config to YAML and loads it, returning `None` when its
    /// names do not resolve.
    pub(crate) fn load_case(&self) -> Result<Option<LoadedConfig>, CaseError> {
        let yaml = serde_yaml_ng::to_string(self)?;
        Ok(LoadedConfig::parse_config_text("c.yml", &yaml).ok())
    }
}
