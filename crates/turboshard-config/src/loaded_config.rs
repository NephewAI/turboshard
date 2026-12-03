//! Bytes to a config: parse the YAML, index its spans, resolve its names.

use std::path::Path;

use super::error::ConfigError;
use super::model::RawConfig;
use super::resolved_config::ResolvedConfig;
use super::source_locator::SourceLocator;
use super::source_text::SourceText;
use super::span::SpanIndex;

/// A config file, loaded.
#[derive(Debug, Clone, PartialEq)]
pub struct LoadedConfig {
    /// The file's name, as errors show it.
    pub path: String,
    /// Its text.
    pub source: SourceText,
    /// Where each key and value sits.
    pub spans: SpanIndex,
    /// The config, with its names resolved.
    pub config: ResolvedConfig,
}

impl LoadedConfig {
    /// Loads a file from disk.
    pub fn read_config_file(path: &String) -> Result<Self, ConfigError> {
        Self::read_in(Path::new(""), path)
    }

    /// Loads `name` from under `root`, and names it so in errors.
    pub fn read_in(root: &Path, name: &String) -> Result<Self, ConfigError> {
        let text =
            std::fs::read_to_string(root.join(name)).map_err(|source| {
                ConfigError::Read {
                    path: name.clone(),
                    source,
                }
            })?;
        Self::parse_config_text(name, SourceText::from(text))
    }

    /// Loads text: parse and shape errors stop at the first; names report all.
    ///
    /// # Examples
    ///
    /// ```
    /// use turboshard_config::{LoadedConfig, SourceText};
    ///
    /// let yaml = "version: 1\nturbo: { tasks: [build] }\n\
    ///             pools: { a: { runs-on: ubuntu-latest } }\n";
    /// let text = SourceText::from(yaml.to_owned());
    /// let loaded =
    ///     LoadedConfig::parse_config_text(&"c.yml".into(), text).unwrap();
    /// assert_eq!(loaded.config.pools.len(), 1);
    /// ```
    pub fn parse_config_text(
        path: &String,
        source: SourceText,
    ) -> Result<Self, ConfigError> {
        let spans = SpanIndex::from_yaml(path, &source)?;
        let at = SourceLocator {
            file: path,
            text: &source,
            spans: &spans,
        };
        let yaml = serde_yaml_ng::Deserializer::from_str(source.as_ref());
        let raw: RawConfig = serde_path_to_error::deserialize(yaml)
            .map_err(|error| ConfigError::build_shape_error(&at, &error))?;
        let config = ResolvedConfig::resolve_config(raw, at)
            .map_err(ConfigError::Unresolved)?;
        Ok(Self {
            path: path.clone(),
            source,
            spans,
            config,
        })
    }
}
