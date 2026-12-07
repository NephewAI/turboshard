//! The check that tags added by the `tags` rules name capabilities, pools and
//! overlays that exist.

use turboshard_plan::TaskTag;

use super::{ListedNames, NameResolver};
use crate::error::NameKind;
use crate::resolve::source::KeyPath;

impl NameResolver<'_> {
    /// Checks that every tag a rule adds names a capability, pool or overlay
    /// that the config defines.
    pub(super) fn check_tag_rules(&mut self, base: &KeyPath) {
        let raw = self.raw;
        let capabilities = self.capabilities.capability_names();
        let capabilities: Vec<String> =
            capabilities.into_iter().map(|name| name.0).collect();
        let pools: Vec<String> =
            raw.pools.keys().map(|pool| pool.0.clone()).collect();
        let overlays: Vec<String> =
            raw.overlays.keys().map(|name| name.0.clone()).collect();
        let kinds = [
            (NameKind::Capability, &capabilities),
            (NameKind::Pool, &pools),
            (NameKind::Overlay, &overlays),
        ];
        raw.tags.0.iter().enumerate().for_each(|(at, rule)| {
            let used_in = format!("in tag rule {}", at.saturating_add(1));
            let path = base.with_key(at.to_string()).with_key("add");
            for (kind, known) in kinds {
                let tags = rule.add.iter().enumerate();
                let names = tags.filter_map(|(index, tag)| {
                    Some((index, Self::name_of_kind(tag, kind)?))
                });
                let listed = ListedNames {
                    kind,
                    known,
                    used_in: &used_in,
                    path: path.clone(),
                };
                self.record_unknown_names(&listed, names);
            }
        });
    }

    /// Returns the name inside a tag when the tag is of the given kind, and
    /// `None` otherwise.
    fn name_of_kind(tag: &TaskTag, kind: NameKind) -> Option<&str> {
        match (tag, kind) {
            (TaskTag::Needs(name), NameKind::Capability) => Some(&name.0),
            (TaskTag::Pool(name), NameKind::Pool) => Some(&name.0),
            (TaskTag::Env(name), NameKind::Overlay) => Some(&name.0),
            _ => None,
        }
    }
}
