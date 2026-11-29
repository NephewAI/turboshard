//! The unknown names a config has, worked out from the config alone.

use crate::config::{ItemIndex, KeyPath, NameKind, RawConfig};

/// A name that names nothing, and the path of the key it is written at.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Broken {
    /// What the name should have named.
    pub kind: NameKind,
    /// Where, as a path.
    pub path: KeyPath,
}

impl Broken {
    /// Every unknown name in a config, from the config alone.
    pub fn all(raw: &RawConfig) -> Vec<Self> {
        let mut broken: Vec<_> =
            Self::capabilities(raw).chain(Self::pools(raw)).collect();
        broken.sort();
        broken
    }

    /// Whether a name is a capability the config can use.
    fn is_known(raw: &RawConfig, name: &turboshard_plan::CapName) -> bool {
        let builtin = turboshard_plan::CapabilitySet::default();
        builtin.capability_kind(name).is_some()
            || raw.capabilities.contains_key(name)
    }

    /// The names in `has` and `refuses` that name no capability.
    fn capabilities(raw: &RawConfig) -> impl Iterator<Item = Self> {
        raw.pools.iter().flat_map(move |(pool, config)| {
            let base = KeyPath::root().key("pools").key(pool.0.clone());
            [("has", &config.has), ("refuses", &config.refuses)]
                .into_iter()
                .flat_map(move |(list, names)| {
                    let at = base.key(list);
                    names
                        .iter()
                        .enumerate()
                        .filter(|(_, name)| !Self::is_known(raw, name))
                        .map(move |(index, _)| Self {
                            kind: NameKind::Capability,
                            path: at.item(ItemIndex(index)),
                        })
                })
        })
    }

    /// The profile entries that name no pool.
    fn pools(raw: &RawConfig) -> impl Iterator<Item = Self> {
        raw.profiles.iter().flat_map(|(profile, names)| {
            let at = KeyPath::root().key("profiles").key(profile.0.clone());
            names
                .iter()
                .enumerate()
                .filter(|(_, name)| !raw.pools.contains_key(*name))
                .map(move |(index, _)| Self {
                    kind: NameKind::Pool,
                    path: at.item(ItemIndex(index)),
                })
        })
    }
}
