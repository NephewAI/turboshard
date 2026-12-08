//! The resolved config, in which every name refers to something the file
//! defines.

use std::collections::BTreeSet;
use std::ops::Deref;

use turboshard_plan::{
    ProfileName, RunsOn, ShardTemplate, TemplateVar, TemplateVariable,
};

use crate::error::ConfigError;
use crate::model::RawConfig;
use crate::model::overlay::TaskOverlay;
use crate::resolve::source::ConfigSource;
use name_resolver::NameResolver;

mod capabilities;
mod name_resolver;

/// # Resolved Config
///
/// The config after name resolution. Every capability, pool and overlay name in
/// it refers to a definition in the same file.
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
    /// # Resolve Config Names
    ///
    /// Checks every name in the file and reports all that point at nothing, or
    /// returns the resolved config.
    ///
    /// # Examples
    ///
    /// ```
    /// use miette::Diagnostic;
    /// use turboshard_config::LoadedConfig;
    ///
    /// let yaml = "tasks: [build]\n\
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

    /// Wraps the config, adding the `default` profile as every pool when the
    /// file does not define one.
    fn with_default_profile(mut raw: RawConfig) -> Self {
        let pools = raw.pools.key_names();
        raw.profiles
            .entry(ProfileName::from("default"))
            .or_insert(pools);
        Self(raw)
    }

    /// # Template User Variables
    ///
    /// Returns the user variables that the config's templates read, which the
    /// `vars` input must supply.
    ///
    /// # Examples
    ///
    /// ```
    /// use turboshard_config::LoadedConfig;
    /// use turboshard_plan::TemplateVariable;
    ///
    /// let yaml = "tasks: [build]\n\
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
mod resolved_tests;
