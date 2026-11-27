//! A config, for one profile: what the planner and the fleet probes take.

use std::collections::BTreeMap;

use turboshard_plan::{
    Capabilities, EnvTemplates, EnvVar, Fleet, JobGroup, Label, Max, Overlay,
    OverlayName, Overlays, PoolName, ProfileName, Reserve, RunContext,
    Selection, ShardIndex, ShardProfile, TaskKey, Template, TemplateContext,
    TemplateError, Units, Vars, Weights,
};

use super::capacity::Probe;
use super::error::ConfigError;
use super::model::Except;
use super::nearest::{Nearest, Word};
use super::resolve::Config;
use turboshard_plan::List;

/// A fixed fleet to probe before planning.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FleetProbe {
    /// The pool.
    pub pool: PoolName,
    /// What to ask GitHub for.
    pub probe: Probe,
    /// Runners count only when they carry all of these.
    pub labels: Vec<Label>,
    /// The variable holding the probe's token; none uses `github-token`.
    pub token_env: Option<EnvVar>,
    /// Free runners to leave unclaimed.
    pub reserve: Reserve,
}

/// What the planner takes from the config, for one profile.
#[derive(Debug, Clone, PartialEq)]
pub struct Selected {
    /// The profile's pools, in config order.
    pub pools: Vec<turboshard_plan::Pool>,
    /// What a task can need.
    pub capabilities: Capabilities,
    /// Which tasks stay.
    pub selection: Selection,
    /// Durations for tasks the remote cache has none for.
    pub weights: Weights,
    /// Which tasks share a shard.
    pub units: Units,
    /// Environment for every task in a shard.
    pub env: EnvTemplates,
    /// The most runners one run starts, the input's or the config's.
    pub max: Option<Max>,
    /// The profile's fixed fleets.
    pub probes: Vec<FleetProbe>,
    /// Overlays as written, their `except` possibly still a template.
    overlays: BTreeMap<OverlayName, super::model::Overlay>,
}

impl Config {
    /// The config for one profile, with the run's `max` over the config's.
    ///
    /// # Examples
    ///
    /// ```
    /// use turboshard::config::{Loaded, SourceText};
    /// use turboshard_plan::{Max, ProfileName};
    ///
    /// let yaml = "version: 1\nturbo: { tasks: [build] }\npools: { a: { runs-on: x } }\n";
    /// let loaded = Loaded::parse(&"c.yml".into(), SourceText::from(yaml.to_owned())).unwrap();
    /// let selected = loaded.config.select(&ProfileName::from("default"), Some(Max(8))).unwrap();
    /// assert_eq!(selected.max, Some(Max(8)));
    /// assert_eq!(selected.pools.len(), 1);
    /// ```
    pub fn select(
        &self,
        profile: &ProfileName,
        max: Option<Max>,
    ) -> Result<Selected, ConfigError> {
        let names = self
            .profiles
            .get(profile)
            .ok_or_else(|| self.unknown(profile))?;
        let mut seen = std::collections::BTreeSet::new();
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
            known: List(known),
        }
    }
}

impl super::model::Pool {
    /// The pool's fleet probe, if it has a capacity.
    fn probe(&self, name: &PoolName) -> Option<FleetProbe> {
        let capacity = self.capacity.as_ref()?;
        Some(FleetProbe {
            pool: name.clone(),
            probe: capacity.probe.clone(),
            labels: capacity.labels.clone(),
            token_env: capacity.token_env.clone(),
            reserve: Reserve(capacity.reserve.0),
        })
    }

    /// The pool as the planner sees it.
    fn planned(&self, name: &PoolName) -> turboshard_plan::Pool {
        turboshard_plan::Pool {
            name: name.clone(),
            group: self.group.clone(),
            runs_on: self.runs_on.clone(),
            has: self.has.clone(),
            refuses: self.refuses.clone(),
            fleet: if self.capacity.is_some() {
                Fleet::Fixed
            } else {
                Fleet::Unlimited
            },
            on_full: self.on_full,
            priority: self.priority,
            cost: self.cost,
            shard: self.shard,
        }
    }
}

impl Selected {
    /// The overlays, each `except` template filled from the run and its `vars`.
    ///
    /// # Examples
    ///
    /// ```
    /// use turboshard::config::{Loaded, SourceText};
    /// use turboshard_plan::{ProfileName, RunContext, Vars};
    ///
    /// let yaml = "version: 1\nturbo: { tasks: [build] }\npools: { a: { runs-on: x } }\noverlays: { n: { except: '{skip}' } }\n";
    /// let loaded = Loaded::parse(&"c.yml".into(), SourceText::from(yaml.to_owned())).unwrap();
    /// let selected = loaded.config.select(&ProfileName::from("default"), None).unwrap();
    /// // `skip` is a user variable, so it must come in `vars`.
    /// assert!(selected.overlays(&Vars::new(), &RunContext::default()).is_err());
    /// ```
    pub fn overlays(
        &self,
        vars: &Vars,
        run: &RunContext,
    ) -> Result<Overlays, TemplateError> {
        let group = JobGroup::default();
        let pool = PoolName::default();
        let profile = ShardProfile::default();
        let context = TemplateContext {
            run,
            vars,
            group: &group,
            pool: &pool,
            index: ShardIndex(1),
            profile: &profile,
        };
        self.overlays
            .iter()
            .map(|(name, overlay)| {
                let except = overlay.except.ids(&context)?;
                Ok((
                    name.clone(),
                    Overlay {
                        when: overlay.when.clone(),
                        except,
                        set: overlay.set.clone(),
                    },
                ))
            })
            .collect()
    }
}

impl Except {
    /// The task ids: as listed, or a template's rendering split on whitespace.
    fn ids(
        &self,
        context: &TemplateContext<'_>,
    ) -> Result<Vec<TaskKey>, TemplateError> {
        match self {
            Self::Ids(ids) => Ok(ids.clone()),
            Self::Template(template) => Self::split(template, context),
        }
    }

    /// A rendered template's words that are task ids.
    fn split(
        template: &Template,
        context: &TemplateContext<'_>,
    ) -> Result<Vec<TaskKey>, TemplateError> {
        let rendered = template.render(context)?;
        Ok(rendered
            .0
            .split_whitespace()
            .filter_map(|word| word.parse().ok())
            .collect())
    }
}
