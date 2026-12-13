//! The check that every `token-from` names a defined plan hook.

use super::{ListedNames, NameResolver};
use crate::error::NameKind;
use crate::resolve::source::KeyPath;

impl NameResolver<'_> {
    /// Checks that every `token-from` names a defined plan hook.
    pub(super) fn check_token_hooks(&mut self, base: &KeyPath) {
        let hooks = self.raw.plan_hooks.keys();
        let known: Vec<String> = hooks.map(|hook| hook.0.clone()).collect();
        let raw = self.raw;
        let used = raw.pools.iter().filter_map(|(pool, config)| {
            let from = config.capacity.as_ref()?.token_from.as_ref()?;
            Some((pool, from.hook.0.as_str()))
        });
        used.for_each(|(pool, hook)| {
            let path = base
                .with_key(pool.0.clone())
                .with_key("capacity")
                .with_key("token-from");
            let listed = ListedNames {
                kind: NameKind::Hook,
                known: &known,
                used_in: &format!("in `token-from` of pool `{pool}`"),
                path,
            };
            self.record_unknown_names(&listed, std::iter::once((0, hook)));
        });
    }
}
