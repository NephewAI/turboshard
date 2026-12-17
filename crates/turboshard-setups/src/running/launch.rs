//! This module starts the setups of a shard, each waiting on the setups it
//! inherits from.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use turboshard_plan::CapName;

use super::RunningSetupsInner;
use crate::check::SetupPlan;
use crate::check::plan::SetupSteps;
use crate::runner::SharedSetupState;
use crate::running::holds::SetupHolds;
use crate::running::settled::SettledSetup;
use crate::running::task::SetupTask;

impl RunningSetupsInner {
    /// Starts every wanted setup in merge order, each after the setups it waits
    /// on.
    pub(super) fn start_setups(
        plan: &SetupPlan,
        wanted: &BTreeSet<CapName>,
        shared: Arc<SharedSetupState>,
        holds: SetupHolds,
    ) -> Self {
        let mut started = Self {
            shared,
            ready: BTreeMap::new(),
            order: plan.merge_order().to_vec(),
            handles: Vec::new(),
            holds,
        };
        plan.merge_order()
            .iter()
            .filter(|cap| wanted.contains(*cap))
            .filter_map(|cap| plan.setup_for(cap).map(|setup| (cap, setup)))
            .for_each(|(cap, setup)| {
                started.spawn_setup(plan, cap, setup);
            });
        started
    }

    /// Starts the task for `cap`, which waits on the setups it inherits from.
    fn spawn_setup(
        &mut self,
        plan: &SetupPlan,
        cap: &CapName,
        setup: &Arc<SetupSteps>,
    ) {
        let waits = plan
            .collect_transitive_waits(cap)
            .into_iter()
            .filter_map(|dep| self.ready.get(&dep).map(|rx| (dep, rx.clone())))
            .collect();
        let task = SetupTask {
            capability: cap.clone(),
            setup: Arc::clone(setup),
            waits,
            hold: self.holds.subscribe_to(cap),
            shared: Arc::clone(&self.shared),
        };
        let (ready, handle) =
            SettledSetup::spawn_task(cap.clone(), task.run_task());
        self.ready.insert(cap.clone(), ready);
        self.handles.push(handle);
    }
}
