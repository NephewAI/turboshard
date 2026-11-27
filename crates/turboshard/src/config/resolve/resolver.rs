//! Collects every problem while checking names.

use turboshard_plan::{CapName, Capabilities, List, PoolName, ProfileName};

use super::locator::{Locator, Side};
use crate::config::capability::Capability;
use crate::config::error::{PoolList, ResolveError};
use crate::config::model::RawConfig;
use crate::config::nearest::{Nearest, Word};
use crate::config::span::{ItemIndex, KeyPath};

/// Collects every problem while checking names.
pub(super) struct Resolver<'a> {
    /// The file as written.
    raw: &'a RawConfig,
    /// Where things are.
    at: Locator<'a>,
    /// The capabilities, as the planner knows them.
    capabilities: Capabilities,
    /// What has gone wrong so far.
    pub(super) problems: Vec<ResolveError>,
}

impl<'a> Resolver<'a> {
    /// A resolver for one file.
    pub(super) fn new(raw: &'a RawConfig, at: Locator<'a>) -> Self {
        Self {
            raw,
            at,
            capabilities: Capability::planner_view(&raw.capabilities),
            problems: Vec::new(),
        }
    }

    /// Runs every check.
    pub(super) fn check(&mut self) {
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
            let at = self.at.place(&path.item(ItemIndex(index)), Side::Value);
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
                let item = path.item(ItemIndex(index));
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
