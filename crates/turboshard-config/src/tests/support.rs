//! Shared test code for the config's properties.

use serde_json::{Value, json};

use crate::{
    ActionRefError, ConfigError, LoadedConfig, RawConfig, SourceOffset,
    SourceText,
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
            "c": { "setup": "$/x" },
            "s": { "steps": [{ "run": "echo" }] }
        }
    })
}

impl RawConfig {
    /// The config as written, and loaded; none when its names don't resolve.
    pub(crate) fn load_case(&self) -> Result<Option<LoadedConfig>, CaseError> {
        let yaml = serde_yaml_ng::to_string(self)?;
        let text = SourceText::from(yaml);
        Ok(LoadedConfig::parse_config_text(&"c.yml".into(), text).ok())
    }
}

impl SourceText {
    /// The text from an offset on; empty when it lies outside the text.
    pub(crate) fn slice_from_offset(&self, at: SourceOffset) -> &str {
        self.0.get(at.0..).unwrap_or_default()
    }
}
