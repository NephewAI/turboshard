//! Choosing a profile's pools out of the config.

use std::collections::BTreeSet;

use turboshard_plan::{CapabilitySet, MaxRunners, ProfileName, SelectSettings};

use super::{FleetProbe, SelectedProfile};
use crate::error::ConfigError;
use crate::error::misspelt::MisspeltName;
use crate::resolve::resolved::ResolvedConfig;

impl ResolvedConfig {
    /// The config for one profile, with the run's `max` over the config's.
    ///
    /// # Examples
    ///
    /// ```
    /// use turboshard_config::LoadedConfig;
    /// use turboshard_plan::{MaxRunners, ProfileName};
    ///
    /// let yaml = "tasks: [build]\n\
    ///             pools: { a: { runs-on: x } }\n";
    /// let loaded =
    ///     LoadedConfig::parse_config_text("c.yml", yaml).unwrap();
    /// let default = ProfileName::from("default");
    /// let max = Some("8".parse().unwrap());
    /// let selected = loaded.config.select_profile(&default, max).unwrap();
    /// assert_eq!(selected.max, max);
    /// assert_eq!(selected.pools.len(), 1);
    /// ```
    pub fn select_profile(
        &self,
        profile: &ProfileName,
        max: Option<MaxRunners>,
    ) -> Result<SelectedProfile<'_>, ConfigError> {
        let names = self
            .profiles
            .get(profile)
            .ok_or_else(|| self.build_unknown_profile_error(profile))?;
        let mut seen = BTreeSet::new();
        let chosen = names
            .iter()
            .filter(|name| seen.insert(*name))
            .filter_map(|name| self.pools.get_key_value(name));
        let chosen: Vec<_> = chosen.collect();
        let pools = chosen
            .iter()
            .map(|(name, pool)| pool.build_runner_pool(name));
        let probes = chosen.iter().filter_map(|(pool, config)| {
            let capacity = config.capacity.as_ref()?;
            Some(FleetProbe { pool, capacity })
        });
        Ok(SelectedProfile {
            pools: pools.collect(),
            capabilities: CapabilitySet::from(&**self),
            selection: SelectSettings::from(&self.select),
            weights: &self.weights,
            tags: &self.tags,
            units: self.units,
            env: &self.env,
            max: max.or(self.max),
            probes: probes.collect(),
            overlays: &self.overlays,
        })
    }

    /// The error for a profile the config doesn't have.
    fn build_unknown_profile_error(&self, name: &ProfileName) -> ConfigError {
        let known: Vec<&str> =
            self.profiles.keys().map(|each| each.0.as_str()).collect();
        let near = MisspeltName(&name.0).find_closest(known.iter().copied());
        let guess = MisspeltName::lead_in(near);
        ConfigError::UnknownProfile {
            name: name.clone(),
            help: format!("{guess}Profiles: {}", known.join(", ")),
        }
    }
}
