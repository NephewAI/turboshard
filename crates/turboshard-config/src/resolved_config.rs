//! Names resolved: every reference in the config points at something.

use std::collections::BTreeSet;
use std::ops::Deref;

use turboshard_plan::{
    ProfileName, RunsOn, ShardTemplate, TemplateVar, TemplateVariable,
};

use super::error::UnknownNames;
use super::model::{RawConfig, TaskOverlay};
use super::source_locator::SourceLocator;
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
    /// use turboshard_config::{LoadedConfig, SourceText};
    ///
    /// let yaml = "version: 1\nturbo: { tasks: [build] }\n\
    ///             pools: { a: { runs-on: x, has: [linx] } }\n";
    /// let text = SourceText::from(yaml.to_owned());
    /// let error = LoadedConfig::parse_config_text(
    ///     &"turboshard.yml".into(),
    ///     text,
    /// )
    /// .unwrap_err();
    /// assert!(error.to_string().contains("unknown capability `linx`"));
    /// ```
    pub fn resolve_config(
        raw: RawConfig,
        at: SourceLocator<'_>,
    ) -> Result<Self, UnknownNames> {
        let mut resolver = NameResolver::new(&raw, at);
        resolver.check_names();
        let unknown = resolver.unknown_names;
        if !unknown.is_empty() {
            return Err(UnknownNames(unknown));
        }
        Ok(Self::with_default_profile(raw))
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
    /// use turboshard_config::{LoadedConfig, SourceText};
    /// use turboshard_plan::TemplateVariable;
    ///
    /// let yaml = "version: 1\nturbo: { tasks: [build] }\n\
    ///             pools: { a: { runs-on: 'x-{spot}' } }\n\
    ///             env: { W: '{workers}' }\n";
    /// let text = SourceText::from(yaml.to_owned());
    /// let loaded =
    ///     LoadedConfig::parse_config_text(&"c.yml".into(), text).unwrap();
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
