//! The tags the `tags` rules add name capabilities, pools and overlays.

use turboshard_plan::TaskTag;

use super::{ListedNames, NameResolver};
use crate::error::NameKind;
use crate::span::{ItemIndex, KeyPath};

impl NameResolver<'_> {
    /// Every tag a rule adds names something the config defines.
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
            let path = base.with_item(ItemIndex(at)).with_key("add");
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

    /// The name a tag gives for one kind, when it is a tag of that kind.
    fn name_of_kind(tag: &TaskTag, kind: NameKind) -> Option<&str> {
        match (tag, kind) {
            (TaskTag::Needs(name), NameKind::Capability) => Some(&name.0),
            (TaskTag::Pool(name), NameKind::Pool) => Some(&name.0),
            (TaskTag::Env(name), NameKind::Overlay) => Some(&name.0),
            _ => None,
        }
    }
}
