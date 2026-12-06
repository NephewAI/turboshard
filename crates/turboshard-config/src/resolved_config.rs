//! Names resolved: every reference in the config points at something.

use std::collections::BTreeSet;
use std::ops::Deref;

use turboshard_plan::{
    ProfileName, RunsOn, ShardTemplate, TemplateVar, TemplateVariable,
};

use super::config_source::ConfigSource;
use super::error::ConfigError;
use super::model::{RawConfig, TaskOverlay};
use name_resolver::NameResolver;

mod capability_set;
mod name_resolver;

/// The config with every name resolved, so no reference in it can dangle.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
#[serde(transparent)]
pub struct ResolvedConfig(RawConfig);

impl Deref for ResolvedConfig {
    type Target = RawConfig;

    fn deref(&self) -> &RawConfig {
        &self.0
    }
}

impl ResolvedConfig {
    /// Checks every name in the file, reporting each that points at nothing.
    ///
    /// # Examples
    ///
    /// ```
    /// use miette::Diagnostic;
    /// use turboshard_config::LoadedConfig;
    ///
    /// let yaml = "version: 1\nturbo: { tasks: [build] }\n\
    ///             pools: { a: { runs-on: x, has: [linx] } }\n";
    /// let error =
    ///     LoadedConfig::parse_config_text("c.yml", yaml).unwrap_err();
    /// let related: Vec<_> = error.related().unwrap().collect();
    /// assert!(related[0].to_string().contains("unknown capability `linx`"));
    /// ```
    pub fn resolve_config(
        raw: RawConfig,
        source: &ConfigSource,
    ) -> Result<Self, ConfigError> {
        let mut resolver = NameResolver::new(&raw, source);
        resolver.check_names();
        let problems = resolver.unknown_names;
        if problems.is_empty() {
            Ok(Self::with_default_profile(raw))
        } else {
            Err(ConfigError::Unresolved { problems })
        }
    }

    /// The config, with the `default` profile filled in.
    fn with_default_profile(mut raw: RawConfig) -> Self {
        let pools = raw.pools.key_names();
        raw.profiles
            .entry(ProfileName::from("default"))
            .or_insert(pools);
        Self(raw)
    }

    /// The user variables the config's templates read; `vars` must supply them.
    ///
    /// # Examples
    ///
    /// ```
    /// use turboshard_config::LoadedConfig;
    /// use turboshard_plan::TemplateVariable;
    ///
    /// let yaml = "version: 1\nturbo: { tasks: [build] }\n\
    ///             pools: { a: { runs-on: 'x-{spot}' } }\n\
    ///             env: { W: '{workers}' }\n";
    /// let loaded =
    ///     LoadedConfig::parse_config_text("c.yml", yaml).unwrap();
    /// let names = loaded.config.user_variables();
    /// let names: Vec<_> = names.into_iter().collect();
    /// assert_eq!(names, [TemplateVariable::from("spot")]);
    /// ```
    #[must_use]
    pub fn user_variables(&self) -> BTreeSet<TemplateVariable> {
        let overlays = self
            .overlays
            .values()
            .flat_map(TaskOverlay::shard_templates);
        let runs_on =
            self.pools.values().filter_map(|pool| match &pool.runs_on {
                RunsOn::Label(template) => Some(template),
                RunsOn::Labels(_) | RunsOn::Group(_) => None,
            });
        self.env
            .values()
            .chain(overlays)
            .chain(runs_on)
            .flat_map(ShardTemplate::named_variables)
            .filter_map(|var| match var {
                TemplateVar::User(name) => Some(name.clone()),
                _ => None,
            })
            .collect()
    }
}

#[cfg(test)]
mod tests;
