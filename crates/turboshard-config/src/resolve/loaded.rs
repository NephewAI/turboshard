//! Loading a config file: parsing its YAML, indexing key positions and
//! resolving names.

use std::path::Path;

use crate::error::ConfigError;
use crate::github_yaml::GithubYaml;
use crate::model::RawConfig;
use crate::resolve::source::ConfigSource;

/// # Loaded Config File
///
/// A config file after loading, holding both the resolved config and the source
/// text that error reports point into.
#[derive(Debug, Clone, PartialEq)]
pub struct LoadedConfig {
    /// The file's name and text, and the position of each key and value in it.
    pub source: ConfigSource,
    /// The config, with every name resolved to something the file defines,
    /// and the `default` profile present.
    pub config: RawConfig,
}

impl LoadedConfig {
    /// # Read Config From Disk
    ///
    /// Reads the file `name` from under the directory `root` and loads it,
    /// using `name` as the file name in errors.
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

    /// # Parse Config Text
    ///
    /// Loads config text. Parse and shape errors stop at the first one, while
    /// unknown names are all reported together.
    ///
    /// # Examples
    ///
    /// ```
    /// use turboshard_config::LoadedConfig;
    ///
    /// let yaml = "tasks: [build]\n\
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
        let mut failed_at = None;
        let raw: RawConfig =
            serde_saphyr::with_deserializer_from_str_with_options(
                text,
                GithubYaml::build_options(),
                |yaml| {
                    serde_path_to_error::deserialize(yaml).map_err(|error| {
                        failed_at = Some(error.path().clone());
                        error.into_inner()
                    })
                },
            )
            .map_err(|error| {
                ConfigError::build_shape_error(
                    &source,
                    failed_at.as_ref(),
                    &error,
                )
            })?;
        let config = raw.resolve_config(&source)?;
        Ok(Self { source, config })
    }
}
