//! Choosing a profile's pools out of the config.

use std::collections::BTreeSet;

use turboshard_plan::{CommaList, MaxRunners, ProfileName};

use super::Selected;
use crate::config::error::ConfigError;
use crate::config::nearest::{Nearest, Word};
use crate::config::resolve::Config;

impl Config {
    /// The config for one profile, with the run's `max` over the config's.
    ///
    /// # Examples
    ///
    /// ```
    /// use turboshard::config::{Loaded, SourceText};
    /// use turboshard_plan::{MaxRunners, ProfileName};
    ///
    /// let yaml = "version: 1\nturbo: { tasks: [build] }\n\
    ///             pools: { a: { runs-on: x } }\n";
    /// let text = SourceText::from(yaml.to_owned());
    /// let loaded = Loaded::parse(&"c.yml".into(), text).unwrap();
    /// let default = ProfileName::from("default");
    /// let max = Some("8".parse().unwrap());
    /// let selected = loaded.config.select(&default, max).unwrap();
    /// assert_eq!(selected.max, max);
    /// assert_eq!(selected.pools.len(), 1);
    /// ```
    pub fn select(
        &self,
        profile: &ProfileName,
        max: Option<MaxRunners>,
    ) -> Result<Selected, ConfigError> {
        let names = self
            .profiles
            .get(profile)
            .ok_or_else(|| self.unknown(profile))?;
        let mut seen = BTreeSet::new();
        let chosen = names
            .iter()
            .filter(|name| seen.insert(*name))
            .filter_map(|name| self.pools.get_key_value(name));
        let (pools, probes): (Vec<_>, Vec<_>) = chosen
            .map(|(name, pool)| (pool.planned(name), pool.probe(name)))
            .unzip();
        let probes = probes.into_iter().flatten().collect();
        Ok(Selected {
            pools,
            capabilities: self.planner_capabilities(),
            selection: self.select.selection(),
            weights: self.weights.clone(),
            units: self.units,
            env: self.env.clone(),
            max: max.or(self.max),
            probes,
            overlays: self.overlays.clone(),
        })
    }

    /// The error for a profile the config doesn't have.
    fn unknown(&self, name: &ProfileName) -> ConfigError {
        let known: Vec<ProfileName> = self.profiles.keys().cloned().collect();
        let options = known.iter().map(|each| Word(&each.0));
        let near = Nearest::of(Word(&name.0), options)
            .map(|near| ProfileName::from(near.0));
        ConfigError::UnknownProfile {
            name: name.clone(),
            near,
            known: CommaList(known),
        }
    }
}
