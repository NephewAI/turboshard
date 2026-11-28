//! Names resolved: every reference in the config points at something.

use std::collections::{BTreeMap, BTreeSet};

use indexmap::IndexMap;
use turboshard_plan::{
    CapName, CapabilitySet, EnvTemplates, MaxRunners, OverlayName, PoolName,
    ProfileName, RunsOn, ShardTemplate, TemplateVar, TemplateVariable,
    UnitRules, WeightRules,
};

use super::capability::Capability;
use super::error::Problems;
use super::model::{
    NonEmpty, Overlay, Pool, PoolNames, RawConfig, RunSettings, Select, Turbo,
};

mod capability;
mod locator;
mod resolver;

pub use locator::Locator;
pub(in crate::config) use locator::Side;
use resolver::Resolver;

/// The config with every name resolved, so no reference in it can dangle.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct Config {
    /// What to run.
    pub turbo: Turbo,
    /// The most runners one run starts in a job group.
    pub max: Option<MaxRunners>,
    /// Which tasks a run keeps.
    pub select: Select,
    /// What a task can need.
    pub capabilities: BTreeMap<CapName, Capability>,
    /// Durations for tasks the remote cache has none for.
    pub weights: WeightRules,
    /// Which tasks share a shard.
    pub units: UnitRules,
    /// Where shards run, in config order.
    pub pools: NonEmpty<IndexMap<PoolName, Pool>>,
    /// Named sets of pools, `default` included.
    pub profiles: BTreeMap<ProfileName, PoolNames>,
    /// Environment for every task in a shard.
    pub env: EnvTemplates,
    /// Extra environment for tasks tagged `env:<name>`.
    pub overlays: BTreeMap<OverlayName, Overlay>,
    /// How a run behaves.
    pub run: RunSettings,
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
        Ok(Self::from_raw(raw))
    }

    /// The config, with the `default` profile filled in.
    fn from_raw(raw: RawConfig) -> Self {
        let mut profiles = raw.profiles;
        profiles
            .entry(ProfileName::from("default"))
            .or_insert_with(|| raw.pools.names());
        Self {
            turbo: raw.turbo,
            max: raw.max,
            select: raw.select,
            capabilities: raw.capabilities,
            weights: raw.weights,
            units: raw.units,
            pools: raw.pools,
            profiles,
            env: raw.env,
            overlays: raw.overlays,
            run: raw.run,
        }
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
