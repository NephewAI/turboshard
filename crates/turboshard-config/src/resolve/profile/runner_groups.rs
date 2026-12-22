//! The `runner-groups` input: which runner groups one run may use.

use std::collections::BTreeMap;
use std::str::FromStr;

use bolero_generator::{TypeGenerator, produce};
use serde_with::DeserializeFromStr;
use turboshard_plan::{InputText, PoolName, TimeFactor};

use super::SelectedProfile;
use crate::model::capacity::CapacityProbe;

/// # Runner Group Choice
///
/// One runner group that a run may use, written `name` or `name@factor`.
#[derive(Debug, Clone, PartialEq, TypeGenerator)]
pub struct GroupChoice {
    /// The name of the organization runner group.
    #[generator(crate::generated_text::generate_text())]
    pub name: String,
    /// Replaces the `time-factor` of the group's pools; `None` keeps theirs.
    pub factor: Option<TimeFactor>,
}

/// # Chosen Runner Groups
///
/// The runner groups that one run may use, separated by whitespace, such as
/// `epyc trx@2.2`. A repository variable can hold them, so that a group can be
/// switched off without a commit.
///
/// # Examples
///
/// ```
/// use turboshard_config::RunnerGroups;
///
/// let groups: RunnerGroups = "epyc trx@2.2".parse().unwrap();
/// assert_eq!(groups.0[1].name, "trx");
/// assert!(groups.0[0].factor.is_none());
/// assert_eq!("trx@fast".parse::<RunnerGroups>().unwrap_err().to_string(),
///     "a runner group is written name or name@factor, with a factor from \
///      0.1 to 10, got `trx@fast`");
/// assert!("trx:label".parse::<RunnerGroups>().is_err());
/// ```
#[derive(Debug, Clone, PartialEq, TypeGenerator, DeserializeFromStr)]
pub struct RunnerGroups(
    /// The groups, in the order the input lists them.
    #[generator(produce::<Vec<_>>().with().len(1usize..=3))]
    pub Vec<GroupChoice>,
);

/// # Invalid Runner Group Error
///
/// The error for an entry that is neither `name` nor `name@factor`.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error(
    "a runner group is written name or name@factor, with a factor from 0.1 to \
     10, got `{0}`"
)]
pub struct GroupChoiceError(pub InputText);

impl FromStr for GroupChoice {
    type Err = GroupChoiceError;

    fn from_str(entry: &str) -> Result<Self, Self::Err> {
        let (name, factor) = entry
            .split_once('@')
            .map_or((entry, None), |(name, factor)| (name, Some(factor)));
        let factor = factor.map(|factor| {
            let number = factor.parse::<f64>().ok()?;
            TimeFactor::try_from(number).ok()
        });
        let is_named = !name.is_empty() && !name.contains(':');
        is_named
            .then(|| name.to_owned())
            .zip(factor.map_or(Some(None), |read| read.map(Some)))
            .map(|(name, factor)| Self { name, factor })
            .ok_or_else(|| GroupChoiceError(InputText::from(entry)))
    }
}

impl FromStr for RunnerGroups {
    type Err = GroupChoiceError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let entries = text.split_whitespace().map(str::parse);
        entries.collect::<Result<_, _>>().map(Self)
    }
}

impl RunnerGroups {
    /// Finds the entry for the runner group with this name.
    fn find_choice(&self, group: &str) -> Option<&GroupChoice> {
        self.0.iter().find(|choice| choice.name == group)
    }
}

impl<'a> SelectedProfile<'a> {
    /// Lists the pools that count a runner group's free runners, each with the
    /// name of its group.
    fn list_group_pools(
        &self,
    ) -> impl Iterator<Item = (&'a PoolName, &'a str)> {
        self.probes
            .iter()
            .filter_map(|probe| match &probe.capacity.probe {
                CapacityProbe::RunnerGroup(group) => {
                    Some((probe.pool, group.as_str()))
                }
                CapacityProbe::RepoRunners(_) => None,
            })
    }

    /// # List Unknown Groups
    ///
    /// Returns the names in `groups` that no pool of the profile counts, such
    /// as a misspelt one.
    pub fn list_unknown_groups<'g>(
        &self,
        groups: &'g RunnerGroups,
    ) -> impl Iterator<Item = &'g str> {
        let names = groups.0.iter().map(|choice| choice.name.as_str());
        names.filter(|name| {
            self.list_group_pools().all(|(_, group)| group != *name)
        })
    }

    /// # Keep Runner Groups
    ///
    /// Leaves out each pool whose runner group isn't among `groups`, and gives
    /// the others the time factor that their entry names. A pool that counts no
    /// runner group stays as it is.
    #[must_use]
    pub fn with_runner_groups(mut self, groups: &RunnerGroups) -> Self {
        let choices: BTreeMap<&PoolName, Option<&GroupChoice>> = self
            .list_group_pools()
            .map(|(pool, group)| (pool, groups.find_choice(group)))
            .collect();
        let is_kept =
            |name: &PoolName| !matches!(choices.get(name), Some(None));
        self.probes.retain(|probe| is_kept(probe.pool));
        self.pools.retain(|pool| is_kept(&pool.name));
        self.pools.iter_mut().for_each(|pool| {
            let choice = choices.get(&pool.name).copied().flatten();
            let own = pool.shard.time_factor;
            pool.shard.time_factor =
                choice.and_then(|choice| choice.factor).unwrap_or(own);
        });
        self
    }
}

#[cfg(test)]
mod runner_groups_tests;
