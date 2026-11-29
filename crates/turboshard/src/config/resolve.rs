//! Names resolved: every reference in the config points at something.

use std::collections::BTreeSet;
use std::ops::Deref;

use turboshard_plan::{
    CapabilitySet, ProfileName, RunsOn, ShardTemplate, TemplateVar,
    TemplateVariable,
};

use super::capability::Capability;
use super::error::Problems;
use super::model::{Overlay, RawConfig};

mod capability;
mod locator;
mod resolver;

pub use locator::Locator;
pub(in crate::config) use locator::Side;
use resolver::Resolver;

/// The config with every name resolved, so no reference in it can dangle.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
#[serde(transparent)]
pub struct Config(RawConfig);

impl Deref for Config {
    type Target = RawConfig;

    fn deref(&self) -> &RawConfig {
        &self.0
    }
}

impl Config {
    /// Checks every name in the file, reporting each that points at nothing.
    ///
    /// # Examples
    ///
    /// ```
    /// use turboshard::config::{Loaded, SourceText};
    ///
    /// let yaml = "version: 1\nturbo: { tasks: [build] }\n\
    ///             pools: { a: { runs-on: x, has: [linx] } }\n";
    /// let text = SourceText::from(yaml.to_owned());
    /// let error = Loaded::parse(&"turboshard.yml".into(), text).unwrap_err();
    /// assert!(error.to_string().contains("unknown capability `linx`"));
    /// ```
    pub fn resolve(raw: RawConfig, at: Locator<'_>) -> Result<Self, Problems> {
        let mut resolver = Resolver::new(&raw, at);
        resolver.check();
        let problems = resolver.problems;
        if !problems.is_empty() {
            return Err(Problems(problems));
        }
        Ok(Self::with_default_profile(raw))
    }

    /// The config, with the `default` profile filled in.
    fn with_default_profile(mut raw: RawConfig) -> Self {
        let pools = raw.pools.names();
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
    /// use turboshard::config::{Loaded, SourceText};
    /// use turboshard_plan::TemplateVariable;
    ///
    /// let yaml = "version: 1\nturbo: { tasks: [build] }\n\
    ///             pools: { a: { runs-on: 'x-{spot}' } }\n\
    ///             env: { W: '{workers}' }\n";
    /// let text = SourceText::from(yaml.to_owned());
    /// let loaded = Loaded::parse(&"c.yml".into(), text).unwrap();
    /// let names = loaded.config.user_variables();
    /// let names: Vec<_> = names.into_iter().collect();
    /// assert_eq!(names, [TemplateVariable::from("spot")]);
    /// ```
    #[must_use]
    pub fn user_variables(&self) -> BTreeSet<TemplateVariable> {
        let overlays = self.overlays.values().flat_map(Overlay::templates);
        let runs_on =
            self.pools.values().filter_map(|pool| match &pool.runs_on {
                RunsOn::Label(template) => Some(template),
                RunsOn::Labels(_) | RunsOn::Group { .. } => None,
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

    /// The capabilities as the planner knows them.
    #[must_use]
    pub fn planner_capabilities(&self) -> CapabilitySet {
        Capability::planner_view(&self.capabilities)
    }
}

#[cfg(test)]
mod tests;
