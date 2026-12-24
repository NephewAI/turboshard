//! The check that every `token-from` names a plan hook that can answer in time.

use super::{ListedNames, NameResolver};
use crate::capability::plan_hook::HookMoment;
use crate::error::NameKind;
use crate::resolve::source::KeyPath;

impl NameResolver<'_> {
    /// Checks that every `token-from` names a defined plan hook that starts
    /// with the plan, because a fleet is probed before the traces are judged.
    pub(super) fn check_token_hooks(&mut self, base: &KeyPath) {
        let known: Vec<String> = (self.raw.plan_hooks.iter())
            .filter(|(_, hook)| hook.when == HookMoment::PlanStarts)
            .map(|(name, _)| name.0.clone())
            .collect();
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
