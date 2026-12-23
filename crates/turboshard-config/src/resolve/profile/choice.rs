//! The selection of one profile's pools and fleet probes from a resolved
//! config.

use std::collections::BTreeSet;

use turboshard_plan::{
    CapabilitySet, MaxRunners, PoolName, ProfileName, RunnerPool,
    SelectSettings,
};

use super::{FleetProbe, SelectedProfile};
use crate::error::ConfigError;
use crate::error::misspelt::MisspeltName;
use crate::model::RawConfig;
use crate::model::pool::PoolConfig;

impl RawConfig {
    /// # Select Profile
    ///
    /// Returns the config for one profile. A `max` from the run takes
    /// precedence over the config's own `max`.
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
        let chosen = self.choose_pools(profile)?;
        Ok(SelectedProfile {
            pools: chosen.build_runner_pools(),
            capabilities: CapabilitySet::from(self),
            selection: SelectSettings::from(&self.select),
            weights: &self.weights,
            batch: &self.batch,
            failure_rates: &self.failure_rates,
            failure_threshold: self.failure_threshold,
            task_ram: self.task_ram.as_ref(),
            units: self.units,
            sparse: self.sparse_checkout.as_ref(),
            env: &self.env,
            max: max.or(self.max),
            wall_target: self.wall_target_seconds,
            min_shard_work: self.min_shard_seconds,
            probes: chosen.list_fleet_probes(),
            overlays: &self.overlays,
        })
    }

    /// Finds the pools that the profile names, in its order and without
    /// repeats.
    fn choose_pools(
        &self,
        profile: &ProfileName,
    ) -> Result<ChosenPools<'_>, ConfigError> {
        let mut seen = BTreeSet::new();
        let listed = self
            .profiles
            .get(profile)
            .ok_or_else(|| self.build_unknown_profile_error(profile))?;
        let named = listed.iter().filter(|name| seen.insert(*name));
        let pools = named.filter_map(|name| self.pools.get_key_value(name));
        Ok(ChosenPools(pools.collect()))
    }

    /// Builds the error for a profile that the config does not define,
    /// suggesting the closest name.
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

/// The pools that a profile names, each with the name it has in the config.
struct ChosenPools<'a>(Vec<(&'a PoolName, &'a PoolConfig)>);

impl<'a> ChosenPools<'a> {
    /// Builds the planner's view of each pool.
    fn build_runner_pools(&self) -> Vec<RunnerPool> {
        let pools = self.0.iter();
        pools
            .map(|(name, pool)| pool.build_runner_pool(name))
            .collect()
    }

    /// Lists the probe of each pool that is a fixed fleet.
    fn list_fleet_probes(&self) -> Vec<FleetProbe<'a>> {
        let fleets = self.0.iter().filter_map(|(pool, config)| {
            let capacity = config.capacity.as_ref()?;
            Some(FleetProbe { pool, capacity })
        });
        fleets.collect()
    }
}
