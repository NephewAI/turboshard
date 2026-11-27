//! The rules a config breaks, worked out from the config alone.

use crate::config::{ItemIndex, KeyPath, RawConfig, ResolveError};

/// The rule a resolve error enforces, without its details.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Rule {
    /// A pool's list names no capability.
    UnknownCapability,
    /// A profile names no pool.
    UnknownPool,
    /// A profile lists nothing.
    EmptyProfile,
    /// No pools, or no tasks.
    Missing,
}

impl Rule {
    /// The rule an error enforces.
    pub fn of(error: &ResolveError) -> Self {
        match error {
            ResolveError::UnknownCapability { .. } => Self::UnknownCapability,
            ResolveError::UnknownPool { .. } => Self::UnknownPool,
            ResolveError::EmptyProfile { .. } => Self::EmptyProfile,
            ResolveError::NoPools { .. } | ResolveError::NoTasks { .. } => {
                Self::Missing
            }
        }
    }
}

/// A rule a config breaks, and the path of the key it breaks it at.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Broken {
    /// The rule.
    pub rule: Rule,
    /// Where, as a path.
    pub path: KeyPath,
}

impl Broken {
    /// Every rule the names in a config break, from the config alone.
    pub fn all(raw: &RawConfig) -> Vec<Self> {
        let mut broken = Self::capabilities(raw);
        broken.extend(Self::profiles(raw));
        broken.sort();
        broken
    }

    /// Whether a name is a capability the config can use.
    fn known(raw: &RawConfig, name: &turboshard_plan::CapName) -> bool {
        let builtin = turboshard_plan::BuiltinHost::ALL
            .iter()
            .any(|host| host.name() == *name);
        builtin || raw.capabilities.contains_key(name)
    }

    /// The names in `has` and `refuses` that name nothing.
    fn capabilities(raw: &RawConfig) -> Vec<Self> {
        let root = KeyPath::root();
        let mut broken = Vec::new();
        for (pool, config) in &raw.pools {
            let base = root.key("pools").key(pool.0.clone());
            let lists = [("has", &config.has), ("refuses", &config.refuses)];
            for (list, names) in lists {
                let unknown = names
                    .iter()
                    .enumerate()
                    .filter(|(_, name)| !Self::known(raw, name));
                broken.extend(unknown.map(|(index, _)| Self {
                    rule: Rule::UnknownCapability,
                    path: base.key(list).item(ItemIndex(index)),
                }));
            }
        }
        broken
    }

    /// The profiles that are empty or name no pool.
    fn profiles(raw: &RawConfig) -> Vec<Self> {
        let root = KeyPath::root();
        let mut broken = Vec::new();
        for (profile, pools) in &raw.profiles {
            let base = root.key("profiles").key(profile.0.clone());
            if pools.is_empty() {
                broken.push(Self {
                    rule: Rule::EmptyProfile,
                    path: base.clone(),
                });
            }
            let unknown = pools
                .iter()
                .enumerate()
                .filter(|(_, name)| !raw.pools.contains_key(*name));
            broken.extend(unknown.map(|(index, _)| Self {
                rule: Rule::UnknownPool,
                path: base.item(ItemIndex(index)),
            }));
        }
        broken
    }
}
