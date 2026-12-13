//! The name resolution of the config, after which every name refers to
//! something the file defines.

use std::collections::BTreeSet;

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
mod token_sources;

impl RawConfig {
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
    ///
    /// A `before-tasks` entry must be a capability with `steps`:
    ///
    /// ```
    /// use miette::Diagnostic;
    /// use turboshard_config::LoadedConfig;
    ///
    /// let yaml = "tasks: [build]\n\
    ///             pools: { a: { runs-on: x } }\n\
    ///             before-tasks: [node]\n";
    /// let error =
    ///     LoadedConfig::parse_config_text("c.yml", yaml).unwrap_err();
    /// let related: Vec<_> = error.related().unwrap().collect();
    /// let said = related[0].to_string();
    /// assert!(said.contains("unknown setup capability `node`"));
    /// ```
    pub fn resolve_config(
        mut self,
        source: &ConfigSource,
    ) -> Result<Self, ConfigError> {
        let mut resolver = NameResolver::new(&self, source);
        resolver.check_names();
        let problems = resolver.unknown_names;
        problems
            .is_empty()
            .then(|| {
                let pools = self.pools.key_names();
                self.profiles
                    .entry(ProfileName::from("default"))
                    .or_insert(pools);
                self
            })
            .ok_or(ConfigError::Unresolved { problems })
            .and_then(|config| config.refuse_two_token_sources(source))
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
