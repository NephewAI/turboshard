//! Bytes to a config: parse the YAML, index its spans, resolve its names.

use std::path::Path;

use super::config_source::ConfigSource;
use super::error::ConfigError;
use super::model::RawConfig;
use super::resolved_config::ResolvedConfig;

/// A config file, loaded.
#[derive(Debug, Clone, PartialEq)]
pub struct LoadedConfig {
    /// The file's name and text, and where each key and value sits.
    pub source: ConfigSource,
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
        Self::parse_config_text(name, &text)
    }

    /// Loads text: parse and shape errors stop at the first; names report all.
    ///
    /// # Examples
    ///
    /// ```
    /// use turboshard_config::LoadedConfig;
    ///
    /// let yaml = "version: 1\nturbo: { tasks: [build] }\n\
    ///             pools: { a: { runs-on: ubuntu-latest } }\n";
    /// let loaded =
    ///     LoadedConfig::parse_config_text("c.yml", yaml).unwrap();
    /// assert_eq!(loaded.config.pools.len(), 1);
    /// ```
    pub fn parse_config_text(
        path: &str,
        text: &str,
    ) -> Result<Self, ConfigError> {
        let source = ConfigSource::index_yaml(path, text)?;
        let yaml = serde_yaml_ng::Deserializer::from_str(text);
        let raw: RawConfig = serde_path_to_error::deserialize(yaml)
            .map_err(|error| ConfigError::build_shape_error(&source, &error))?;
        let config = ResolvedConfig::resolve_config(raw, &source)?;
        Ok(Self { source, config })
    }
}
