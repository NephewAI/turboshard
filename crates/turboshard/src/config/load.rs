//! Bytes to a config: parse the YAML, index its spans, resolve its names.

use super::error::ConfigError;
use super::model::RawConfig;
use super::resolve::{Config, Locator};
use super::source::SourceText;
use super::span::SpanIndex;
use crate::actions::protocol::SourcePath;

/// A config file, loaded.
#[derive(Debug, Clone, PartialEq)]
pub struct Loaded {
    /// The file's name, as errors show it.
    pub path: SourcePath,
    /// Its text.
    pub source: SourceText,
    /// Where each key and value sits.
    pub spans: SpanIndex,
    /// The config.
    pub config: Config,
}

impl Loaded {
    /// Loads a file from disk.
    pub fn read(path: &SourcePath) -> Result<Self, ConfigError> {
        let text =
            std::fs::read_to_string(path.as_ref()).map_err(|source| {
                ConfigError::Read {
                    path: path.clone(),
                    source,
                }
            })?;
        Self::parse(path, SourceText::from(text))
    }

    /// Loads text: parse and shape errors stop at the first; names report all.
    ///
    /// # Examples
    ///
    /// ```
    /// use turboshard::config::{Loaded, SourceText};
    ///
    /// let yaml = "version: 1\nturbo: { tasks: [build] }\n\
    ///             pools: { a: { runs-on: ubuntu-latest } }\n";
    /// let text = SourceText::from(yaml.to_owned());
    /// let loaded = Loaded::parse(&"c.yml".into(), text).unwrap();
    /// assert_eq!(loaded.config.pools.len(), 1);
    /// ```
    pub fn parse(
        path: &SourcePath,
        source: SourceText,
    ) -> Result<Self, ConfigError> {
        let spans = SpanIndex::from_yaml(path, &source)?;
        let at = Locator {
            file: path,
            text: &source,
            spans: &spans,
        };
        let yaml = serde_yaml_ng::Deserializer::from_str(source.as_ref());
        let raw: RawConfig = serde_path_to_error::deserialize(yaml)
            .map_err(|error| ConfigError::shape(&at, &error))?;
        let config =
            Config::resolve(raw, at).map_err(ConfigError::Unresolved)?;
        Ok(Self {
            path: path.clone(),
            source,
            spans,
            config,
        })
    }
}
