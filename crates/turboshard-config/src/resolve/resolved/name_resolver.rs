//! The checks that find every capability, pool and overlay name the config uses
//! but does not define.

use turboshard_plan::CapabilitySet;

use crate::error::misspelt::MisspeltName;
use crate::error::{NameKind, UnknownNameError};
use crate::model::RawConfig;
use crate::resolve::source::{ConfigSource, KeyPath};

mod token_hooks;

/// Checks the config's names against its definitions and collects every unknown
/// one.
pub(super) struct NameResolver<'a> {
    /// The config as the file wrote it.
    raw: &'a RawConfig,
    /// The file text and the positions of its keys and values.
    source: &'a ConfigSource,
    /// The capabilities in the form that the planner uses.
    capabilities: CapabilitySet,
    /// Every unknown name found so far.
    pub(super) unknown_names: Vec<UnknownNameError>,
}

impl<'a> NameResolver<'a> {
    /// Creates a resolver for one config file.
    pub(super) fn new(raw: &'a RawConfig, source: &'a ConfigSource) -> Self {
        Self {
            raw,
            source,
            capabilities: CapabilitySet::from(raw),
            unknown_names: Vec::new(),
        }
    }

    /// Runs every name check and records the unknown names.
    pub(super) fn check_names(&mut self) {
        let root = KeyPath::default();
        self.check_pools(&root.with_key("pools"));
        self.check_profiles(&root.with_key("profiles"));
        self.check_before_tasks(&root.with_key("before-tasks"));
        self.check_token_hooks(&root.with_key("pools"));
    }

    /// Checks that every `before-tasks` entry names a setup capability.
    fn check_before_tasks(&mut self, path: &KeyPath) {
        let known: Vec<String> = self
            .capabilities
            .setup_capabilities()
            .map(|(name, _)| name.0.clone())
            .collect();
        let raw = self.raw;
        let names = raw.before_tasks.iter().map(|name| name.0.as_str());
        let listed = ListedNames {
            kind: NameKind::Setup,
            known: &known,
            used_in: "in `before-tasks`",
            path: path.clone(),
        };
        self.record_unknown_names(&listed, names.enumerate());
    }

    /// Checks that every `has` and `refuses` entry of every pool names a
    /// defined capability.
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

    /// Checks that every profile lists only pools that the config defines.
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

    /// Records each listed name that is not one of the known names.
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
            let path = listed.path.with_key(index.to_string());
            self.unknown_names.push(UnknownNameError {
                kind: listed.kind,
                name: name.to_owned(),
                used_in: listed.used_in.to_owned(),
                src: self.source.to_named_source(),
                at: self.source.value_span_at(&path),
                help: listed.kind.describe_fix(name, near, listed.known),
            });
        });
    }
}

/// A list of names in the config, together with the names that it may hold.
struct ListedNames<'a> {
    /// The kind of definition that the names should refer to.
    kind: NameKind,
    /// The names that the config defines.
    known: &'a [String],
    /// A phrase that says where the list is, for the error message.
    used_in: &'a str,
    /// The key path of the list in the file.
    path: KeyPath,
}
