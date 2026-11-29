//! Collects every problem while checking names.

use turboshard_plan::{CapabilitySet, CommaList};

use super::locator::{Locator, Side};
use crate::config::capability::Capability;
use crate::config::error::{NameKind, UnknownName, Usage, WrittenName};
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
    capabilities: CapabilitySet,
    /// What has gone wrong so far.
    pub(super) problems: Vec<UnknownName>,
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
        self.check_pools(&root.key("pools"));
        self.check_profiles(&root.key("profiles"));
    }

    /// Every `has` and `refuses` names a capability.
    fn check_pools(&mut self, base: &KeyPath) {
        let known = self.capabilities.capability_names();
        let known: Vec<WrittenName> =
            known.into_iter().map(|name| WrittenName(name.0)).collect();
        for (pool, config) in self.raw.pools.iter() {
            let path = base.key(pool.0.clone());
            let lists = [("has", &config.has), ("refuses", &config.refuses)];
            for (list, names) in lists {
                let within = Usage(format!("in `{list}` of pool `{pool}`"));
                let names = names.iter().map(|name| name.0.as_str());
                let listed = Listed {
                    kind: NameKind::Capability,
                    known: &known,
                    within: &within,
                    path: path.key(list),
                };
                self.check_names(&listed, names);
            }
        }
    }

    /// Every profile lists only pools that exist.
    fn check_profiles(&mut self, base: &KeyPath) {
        let known: Vec<WrittenName> = self
            .raw
            .pools
            .keys()
            .map(|pool| WrittenName(pool.0.clone()))
            .collect();
        for (profile, pools) in &self.raw.profiles {
            let within = Usage(format!("in profile `{profile}`"));
            let names = pools.iter().map(|pool| pool.0.as_str());
            let listed = Listed {
                kind: NameKind::Pool,
                known: &known,
                within: &within,
                path: base.key(profile.0.clone()),
            };
            self.check_names(&listed, names);
        }
    }

    /// Records each listed name that isn't one of the known ones.
    fn check_names<'n>(
        &mut self,
        listed: &Listed<'_>,
        names: impl Iterator<Item = &'n str>,
    ) {
        let unknown = names.enumerate().filter(|(_, name)| {
            !listed.known.iter().any(|each| each.0 == *name)
        });
        for (index, name) in unknown {
            let options = listed.known.iter().map(|each| Word(&each.0));
            let near = Nearest::of(Word(name), options)
                .map(|near| WrittenName::from(near.0));
            let at = self
                .at
                .place(&listed.path.item(ItemIndex(index)), Side::Value);
            self.problems.push(UnknownName {
                kind: listed.kind,
                name: WrittenName::from(name),
                within: listed.within.clone(),
                near,
                known: CommaList(listed.known.to_vec()),
                at,
            });
        }
    }
}

/// A list of names in the config, and the names it may hold.
struct Listed<'a> {
    /// What the names should name.
    kind: NameKind,
    /// The names that exist.
    known: &'a [WrittenName],
    /// Where the list is, as words.
    within: &'a Usage,
    /// Where the list is, as a path.
    path: KeyPath,
}
