//! Collects every unknown name while checking the config's names.

use turboshard_plan::{CapabilitySet, CommaList};

mod tag_rules;

use crate::error::{NameKind, UnknownNameError};
use crate::misspelt_name::MisspeltName;
use crate::model::RawConfig;
use crate::source_locator::{PlaceSide, SourceLocator};
use crate::span::{ItemIndex, KeyPath};

/// Collects every unknown name while checking the config's names.
pub(super) struct NameResolver<'a> {
    /// The file as written.
    raw: &'a RawConfig,
    /// Where things are.
    at: SourceLocator<'a>,
    /// The capabilities, as the planner knows them.
    capabilities: CapabilitySet,
    /// Every unknown name found so far.
    pub(super) unknown_names: Vec<UnknownNameError>,
}

impl<'a> NameResolver<'a> {
    /// A resolver for one file.
    pub(super) fn new(raw: &'a RawConfig, at: SourceLocator<'a>) -> Self {
        Self {
            raw,
            at,
            capabilities: CapabilitySet::from(raw),
            unknown_names: Vec::new(),
        }
    }

    /// Runs every check.
    pub(super) fn check_names(&mut self) {
        let root = KeyPath::from_root();
        self.check_pools(&root.with_key("pools"));
        self.check_profiles(&root.with_key("profiles"));
        self.check_tag_rules(&root.with_key("tags"));
    }

    /// Every `has` and `refuses` names a capability.
    fn check_pools(&mut self, base: &KeyPath) {
        let known = self.capabilities.capability_names();
        let known: Vec<String> = known.into_iter().map(|name| name.0).collect();
        let raw = self.raw;
        raw.pools.iter().for_each(|(pool, config)| {
            let path = base.with_key(pool.0.clone());
            let lists = [("has", &config.has), ("refuses", &config.refuses)];
            for (list, names) in lists {
                let used_in = format!("in `{list}` of pool `{pool}`");
                let names =
                    names.iter().map(|name| name.0.as_str()).enumerate();
                let listed = ListedNames {
                    kind: NameKind::Capability,
                    known: &known,
                    used_in: &used_in,
                    path: path.with_key(list),
                };
                self.record_unknown_names(&listed, names);
            }
        });
    }

    /// Every profile lists only pools that exist.
    fn check_profiles(&mut self, base: &KeyPath) {
        let known: Vec<String> =
            self.raw.pools.keys().map(|pool| pool.0.clone()).collect();
        let raw = self.raw;
        raw.profiles.iter().for_each(|(profile, pools)| {
            let used_in = format!("in profile `{profile}`");
            let names = pools.iter().map(|pool| pool.0.as_str()).enumerate();
            let listed = ListedNames {
                kind: NameKind::Pool,
                known: &known,
                used_in: &used_in,
                path: base.with_key(profile.0.clone()),
            };
            self.record_unknown_names(&listed, names);
        });
    }

    /// Records each listed name that isn't one of the known ones.
    fn record_unknown_names<'n>(
        &mut self,
        listed: &ListedNames<'_>,
        names: impl Iterator<Item = (usize, &'n str)>,
    ) {
        let unknown = names
            .filter(|(_, name)| !listed.known.iter().any(|each| each == *name));
        unknown.for_each(|(index, name)| {
            let options = listed.known.iter().map(String::as_str);
            let near = MisspeltName(name).find_closest(options);
            let at = self.at.place_path(
                &listed.path.with_item(ItemIndex(index)),
                PlaceSide::Value,
            );
            self.unknown_names.push(UnknownNameError {
                kind: listed.kind,
                name: name.to_owned(),
                used_in: listed.used_in.to_owned(),
                near: near.map(str::to_owned),
                known: CommaList(listed.known.to_vec()),
                at,
            });
        });
    }
}

/// A list of names in the config, and the names it may hold.
struct ListedNames<'a> {
    /// What the names should name.
    kind: NameKind,
    /// The names that exist.
    known: &'a [String],
    /// Where the list is, as words.
    used_in: &'a str,
    /// Where the list is, as a path.
    path: KeyPath,
}
