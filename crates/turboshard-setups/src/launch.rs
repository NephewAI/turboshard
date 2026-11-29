//! The tasks being set up, each waiting on what it inherits from.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use tokio::task::AbortHandle;
use turboshard_plan::CapName;

use super::check::SetupPlan;
use super::ready::{Capability, Settled};
use super::runner::Shared;
use super::task::SetupTask;

/// The setups started for a shard.
pub(super) struct Launch {
    /// Each started setup, waited on by others.
    pub(super) ready: BTreeMap<CapName, Capability>,
    /// The tasks running the setups.
    pub(super) handles: Vec<AbortHandle>,
}

impl Launch {
    /// Starts every wanted setup in merge order, after what it waits on.
    pub(super) fn start(
        plan: &SetupPlan,
        wanted: &BTreeSet<CapName>,
        shared: &Arc<Shared>,
    ) -> Self {
        let mut launch = Self {
            ready: BTreeMap::new(),
            handles: Vec::new(),
        };
        for cap in plan.order().iter().filter(|cap| wanted.contains(*cap)) {
            launch.spawn(plan, cap, shared);
        }
        launch
    }

    /// Starts the task for `cap`, waiting on what it inherits from.
    fn spawn(&mut self, plan: &SetupPlan, cap: &CapName, shared: &Arc<Shared>) {
        let Some(setup) = plan.setup(cap) else {
            return;
        };
        let waits = plan
            .inherits(cap)
            .into_iter()
            .filter_map(|dep| self.ready.get(&dep).map(|rx| (dep, rx.clone())))
            .collect();
        let task = SetupTask {
            capability: cap.clone(),
            setup: Arc::clone(setup),
            waits,
            shared: Arc::clone(shared),
        };
        let (ready, handle) = Settled::spawn_task(cap.clone(), task.run());
        self.ready.insert(cap.clone(), ready);
        self.handles.push(handle);
    }
}
