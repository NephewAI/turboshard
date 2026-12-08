//! The reference check that decides whether every name in a generated config
//! refers to a definition.

use turboshard_plan::{CapabilitySet, TaskTag};

use crate::RawConfig;

impl RawConfig {
    /// Returns whether every name that the config uses refers to something the
    /// config defines.
    pub(crate) fn names_all_resolve(&self) -> bool {
        let capabilities = CapabilitySet::from(self);
        let mut used = self
            .pools
            .values()
            .flat_map(|pool| pool.has.iter().chain(&pool.refuses));
        used.all(|name| capabilities.capability_kind(name).is_some())
            && self.profiles_name_pools()
            && self.tags_name_things()
    }

    /// Returns whether every profile entry is a defined pool.
    fn profiles_name_pools(&self) -> bool {
        let mut listed = self.profiles.values().flat_map(|pools| pools.iter());
        listed.all(|pool| self.pools.contains_key(pool))
    }

    /// Returns whether every tag that a rule adds names a defined capability,
    /// pool or overlay.
    fn tags_name_things(&self) -> bool {
        let capabilities = CapabilitySet::from(self);
        let mut tags = self.tags.0.iter().flat_map(|rule| rule.add.iter());
        tags.all(|tag| match tag {
            TaskTag::Needs(name) => {
                capabilities.capability_kind(name).is_some()
            }
            TaskTag::Pool(name) => self.pools.contains_key(name),
            TaskTag::Env(name) => self.overlays.contains_key(name),
            TaskTag::Other(_) => true,
        })
    }
}
