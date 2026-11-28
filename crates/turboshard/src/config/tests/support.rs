//! Shared test code for the config's properties.

use crate::config::{
    ActionRefError, ConfigError, Loaded, RawConfig, SourceText,
};
use crate::environment::{EnvironmentError, InputError};

mod broken;
mod repo;
mod sample;

pub use broken::{Broken, Rule};
pub use repo::RepoConfig;
pub use sample::Sample;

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
    /// An input that doesn't parse.
    #[error(transparent)]
    Input(#[from] InputError),
    /// An environment that doesn't build.
    #[error(transparent)]
    Environment(#[from] EnvironmentError),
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

impl RawConfig {
    /// The config as written, and loaded; none when its names don't resolve.
    pub(crate) fn loaded(&self) -> Result<Option<Loaded>, CaseError> {
        let yaml = serde_yaml_ng::to_string(self)?;
        let text = SourceText::from(yaml);
        Ok(Loaded::parse(&"c.yml".into(), text).ok())
    }
}

impl SourceText {
    /// The text a span covers; empty when it lies outside the text.
    pub(crate) fn covered(&self, span: super::super::ByteSpan) -> &str {
        self.0.get(span.start.0..span.end.0).unwrap_or_default()
    }
}
