//! The hooks that start with the plan.

use std::collections::{BTreeMap, BTreeSet};

use eyre::ensure;
use turboshard_config::{HookMoment, PlanHook};
use turboshard_plan::CapName;
use turboshard_setups::SetupPlan;

/// The names of the hooks that start with the plan, none of which reads a step
/// of a hook that is held back until the traces are judged.
pub(super) struct StartingHooks(pub(super) BTreeSet<CapName>);

impl StartingHooks {
    /// Lists the hooks that start with the plan, and fails when one of them
    /// waits for a hook that is held back, since the plan judges no traces
    /// before the first ones answer.
    pub(super) fn list_starting(
        plan: &SetupPlan,
        hooks: &BTreeMap<CapName, PlanHook>,
    ) -> eyre::Result<Self> {
        let starts = |name: &CapName| {
            hooks
                .get(name)
                .is_some_and(|hook| hook.when == HookMoment::PlanStarts)
        };
        let names: BTreeSet<CapName> =
            hooks.keys().filter(|name| starts(name)).cloned().collect();
        let needed = plan.resolve_needed_setups(&names, &BTreeSet::new());
        let held = needed.iter().find(|name| !starts(name));
        ensure!(
            held.is_none(),
            "a plan hook that starts with the plan reads a step of `{}`, which \
             starts only once the traces are judged",
            held.map_or("", |name| &name.0)
        );
        Ok(Self(names))
    }
}
