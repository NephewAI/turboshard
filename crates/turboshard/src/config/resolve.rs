//! Names resolved: every reference in the config points at something.

use std::collections::{BTreeMap, BTreeSet};

use indexmap::IndexMap;
use turboshard_plan::{
    CapName, Capabilities, CapabilityKind, EnvTemplates, List, Max,
    OverlayName, PoolName, ProfileName, RunsOn, Seconds, Template,
    TemplateVariable, Units, Var, Weights,
};

use super::capability::Capability;
use super::error::{Place, PoolList, Problems, ResolveError};
use super::model::{Overlay, Pool, RawConfig, RunSettings, Select, Turbo};
use super::nearest::{Nearest, Word};
use super::source::SourceText;
use super::span::{KeyPath, SpanIndex};
use crate::actions::protocol::SourcePath;

/// The config with every name resolved, so no reference in it can dangle.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct Config {
    /// What to run.
    pub turbo: Turbo,
    /// The most runners one run starts in a job group.
    pub max: Option<Max>,
    /// Which tasks a run keeps.
    pub select: Select,
    /// What a task can need.
    pub capabilities: BTreeMap<CapName, Capability>,
    /// Durations for tasks the remote cache has none for.
    pub weights: Weights,
    /// Which tasks share a shard.
    pub units: Units,
    /// Where shards run, in config order.
    pub pools: IndexMap<PoolName, Pool>,
    /// Named sets of pools, `default` included.
    pub profiles: BTreeMap<ProfileName, Vec<PoolName>>,
    /// Environment for every task in a shard.
    pub env: EnvTemplates,
    /// Extra environment for tasks tagged `env:<name>`.
    pub overlays: BTreeMap<OverlayName, Overlay>,
    /// How a run behaves.
    pub run: RunSettings,
}

/// Where things are in the file, for errors.
#[derive(Debug, Clone, Copy)]
pub struct Locator<'a> {
    /// The file's name.
    pub file: &'a SourcePath,
    /// Its text.
    pub text: &'a SourceText,
    /// Its keys and values.
    pub spans: &'a SpanIndex,
}

/// Which end of an entry an error points at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Side {
    /// The key.
    Key,
    /// The value.
    Value,
}

impl Locator<'_> {
    /// Where a path is, or its nearest ancestor that is.
    pub(super) fn place(&self, path: &KeyPath, side: Side) -> Place {
        let mut path = path.clone();
        loop {
            if let Some(span) = self.spans.get(&path) {
                let at = match side {
                    Side::Key => span.key.start,
                    Side::Value => span.value.start,
                };
                return Place(self.text.location(self.file, at));
            }
            let Some(parent) = path.parent() else {
                let start = super::source::Offset(0);
                return Place(self.text.location(self.file, start));
            };
            path = parent;
        }
    }
}

/// Collects every problem while checking names.
struct Resolver<'a> {
    /// The file as written.
    raw: &'a RawConfig,
    /// Where things are.
    at: Locator<'a>,
    /// The capabilities, as the planner knows them.
    capabilities: Capabilities,
    /// What has gone wrong so far.
    problems: Vec<ResolveError>,
}

impl Config {
    /// Checks every name in the file, reporting every one that points at nothing.
    ///
    /// # Examples
    ///
    /// ```
    /// use turboshard::config::{Loaded, SourceText};
    ///
    /// let text = SourceText::from("version: 1\nturbo: { tasks: [build] }\npools: { a: { runs-on: x, has: [linx] } }\n".to_owned());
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
        let every: Vec<PoolName> = raw.pools.keys().cloned().collect();
        profiles
            .entry(ProfileName::from("default"))
            .or_insert(every);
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

    /// The user variables the config's templates read, which the `vars` input must supply.
    ///
    /// # Examples
    ///
    /// ```
    /// use turboshard::config::{Loaded, SourceText};
    /// use turboshard_plan::TemplateVariable;
    ///
    /// let yaml = "version: 1\nturbo: { tasks: [build] }\npools: { a: { runs-on: 'x-{spot}' } }\nenv: { W: '{workers}' }\n";
    /// let loaded = Loaded::parse(&"c.yml".into(), SourceText::from(yaml.to_owned())).unwrap();
    /// let names = loaded.config.user_variables();
    /// assert_eq!(names.into_iter().collect::<Vec<_>>(), [TemplateVariable::from("spot")]);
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
            .flat_map(Template::variables)
            .filter_map(|var| match var {
                Var::User(name) => Some(name.clone()),
                _ => None,
            })
            .collect()
    }

    /// The capabilities as the planner knows them.
    #[must_use]
    pub fn planner_capabilities(&self) -> Capabilities {
        planner_view(&self.capabilities)
    }
}

/// The planner's view of the config's capabilities.
fn planner_view(defined: &BTreeMap<CapName, Capability>) -> Capabilities {
    let defined = defined
        .iter()
        .map(|(name, capability)| (name.clone(), capability.kind()))
        .collect();
    Capabilities { defined }
}

impl Capability {
    /// How the planner sees this capability.
    #[must_use]
    pub fn kind(&self) -> CapabilityKind {
        match self {
            Self::Host => CapabilityKind::Host,
            Self::Action { setup_seconds, .. }
            | Self::Steps { setup_seconds, .. } => {
                CapabilityKind::Setup(*setup_seconds)
            }
        }
    }

    /// What the setup takes, for planning; zero for a host.
    #[must_use]
    pub fn seconds(&self) -> Seconds {
        match self.kind() {
            CapabilityKind::Host => Seconds(0),
            CapabilityKind::Setup(seconds) => seconds,
        }
    }
}

impl<'a> Resolver<'a> {
    /// A resolver for one file.
    fn new(raw: &'a RawConfig, at: Locator<'a>) -> Self {
        Self {
            raw,
            at,
            capabilities: planner_view(&raw.capabilities),
            problems: Vec::new(),
        }
    }

    /// Runs every check.
    fn check(&mut self) {
        let root = KeyPath::root();
        if self.raw.turbo.tasks.is_empty() {
            let at = self.at.place(&root.key("turbo").key("tasks"), Side::Key);
            self.problems.push(ResolveError::NoTasks { at });
        }
        if self.raw.pools.is_empty() {
            let at = self.at.place(&root.key("pools"), Side::Key);
            self.problems.push(ResolveError::NoPools { at });
        }
        self.check_pools(&root.key("pools"));
        self.check_profiles(&root.key("profiles"));
    }

    /// Every `has` and `refuses` names a capability.
    fn check_pools(&mut self, base: &KeyPath) {
        for (name, pool) in &self.raw.pools {
            let path = base.key(name.0.clone());
            self.check_list(name, PoolList::Has, &pool.has, &path);
            self.check_list(name, PoolList::Refuses, &pool.refuses, &path);
        }
    }

    /// One of a pool's lists names only capabilities.
    fn check_list(
        &mut self,
        pool: &PoolName,
        list: PoolList,
        names: &[CapName],
        path: &KeyPath,
    ) {
        let path = path.key(list.to_string());
        for (index, name) in names.iter().enumerate() {
            if self.capabilities.kind(name).is_some() {
                continue;
            }
            let known = self.capabilities.names();
            let options = known.iter().map(|each| Word(&each.0));
            let near = Nearest::of(Word(&name.0), options)
                .map(|near| CapName::from(near.0));
            let at = self
                .at
                .place(&path.item(super::span::ItemIndex(index)), Side::Value);
            self.problems.push(ResolveError::UnknownCapability {
                list,
                pool: pool.clone(),
                name: name.clone(),
                near,
                known: List(known),
                at,
            });
        }
    }

    /// Every profile lists pools, and only pools that exist.
    fn check_profiles(&mut self, base: &KeyPath) {
        for (profile, pools) in &self.raw.profiles {
            let path = base.key(profile.0.clone());
            if pools.is_empty() {
                let at = self.at.place(&path, Side::Value);
                self.problems.push(ResolveError::EmptyProfile {
                    profile: profile.clone(),
                    at,
                });
            }
            for (index, name) in pools.iter().enumerate() {
                let item = path.item(super::span::ItemIndex(index));
                self.check_pool(profile, name, &item);
            }
        }
    }

    /// A profile's pool exists.
    fn check_pool(
        &mut self,
        profile: &ProfileName,
        name: &PoolName,
        item: &KeyPath,
    ) {
        if self.raw.pools.contains_key(name) {
            return;
        }
        let known: Vec<PoolName> = self.raw.pools.keys().cloned().collect();
        let options = known.iter().map(|each| Word(&each.0));
        let near = Nearest::of(Word(&name.0), options)
            .map(|near| PoolName::from(near.0));
        let at = self.at.place(item, Side::Value);
        self.problems.push(ResolveError::UnknownPool {
            profile: profile.clone(),
            name: name.clone(),
            near,
            known: List(known),
            at,
        });
    }
}

#[cfg(test)]
mod tests;
