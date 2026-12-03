//! The unknown names a config must be reported for, from the config alone.

use turboshard_plan::TaskTag;

use crate::{ItemIndex, KeyPath, NameKind, RawConfig};

/// A name that names nothing, and the path of the key it is written at.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct ExpectedUnknownName {
    /// What the name should have named.
    pub kind: NameKind,
    /// Where, as a path.
    pub path: KeyPath,
}

impl ExpectedUnknownName {
    /// Every unknown name in a config, from the config alone.
    pub fn list_expected(raw: &RawConfig) -> Vec<Self> {
        let mut broken: Vec<_> = Self::capability_expected(raw)
            .chain(Self::pool_expected(raw))
            .chain(Self::tag_expected(raw))
            .collect();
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
    fn capability_expected(raw: &RawConfig) -> impl Iterator<Item = Self> {
        raw.pools.iter().flat_map(move |(pool, config)| {
            let base = KeyPath::from_root()
                .with_key("pools")
                .with_key(pool.0.clone());
            [("has", &config.has), ("refuses", &config.refuses)]
                .into_iter()
                .flat_map(move |(list, names)| {
                    let at = base.with_key(list);
                    names
                        .iter()
                        .enumerate()
                        .filter(|(_, name)| !Self::is_known(raw, name))
                        .map(move |(index, _)| Self {
                            kind: NameKind::Capability,
                            path: at.with_item(ItemIndex(index)),
                        })
                })
        })
    }

    /// The tags a rule adds that name no capability, pool or overlay.
    fn tag_expected(raw: &RawConfig) -> impl Iterator<Item = Self> {
        raw.tags.0.iter().enumerate().flat_map(move |(at, rule)| {
            let base = KeyPath::from_root()
                .with_key("tags")
                .with_item(ItemIndex(at))
                .with_key("add");
            rule.add.iter().enumerate().filter_map(move |(index, tag)| {
                let kind = match tag {
                    TaskTag::Needs(name) if !Self::is_known(raw, name) => {
                        NameKind::Capability
                    }
                    TaskTag::Pool(name) if !raw.pools.contains_key(name) => {
                        NameKind::Pool
                    }
                    TaskTag::Env(name) if !raw.overlays.contains_key(name) => {
                        NameKind::Overlay
                    }
                    _ => return None,
                };
                Some(Self {
                    kind,
                    path: base.with_item(ItemIndex(index)),
                })
            })
        })
    }

    /// The profile entries that name no pool.
    fn pool_expected(raw: &RawConfig) -> impl Iterator<Item = Self> {
        raw.profiles.iter().flat_map(|(profile, names)| {
            let at = KeyPath::from_root()
                .with_key("profiles")
                .with_key(profile.0.clone());
            names
                .iter()
                .enumerate()
                .filter(|(_, name)| !raw.pools.contains_key(*name))
                .map(move |(index, _)| Self {
                    kind: NameKind::Pool,
                    path: at.with_item(ItemIndex(index)),
                })
        })
    }
}
