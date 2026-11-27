//! The channels and tasks being set up.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};

use tokio::sync::watch;
use tokio::task::AbortHandle;
use turboshard_plan::CapName;

use super::check::SetupPlan;
use super::ready::{Ready, Settled};
use super::runner::Shared;
use super::status::Timings;
use super::task::SetupTask;

/// The channels and tasks being set up.
pub(super) struct Launch<'p> {
    /// The checked setups.
    plan: &'p SetupPlan,
    /// What the setups share.
    pub(super) shared: Arc<Shared>,
    /// Where each setup's times go.
    pub(super) timings: Timings,
    /// What each setup settles on, as others read it.
    pub(super) ready: BTreeMap<CapName, Ready>,
    /// Where each setup sends what it settles on.
    senders: BTreeMap<CapName, watch::Sender<Settled>>,
}

impl<'p> Launch<'p> {
    /// A channel for each wanted setup.
    pub(super) fn open(
        plan: &'p SetupPlan,
        wanted: &BTreeSet<CapName>,
        shared: Arc<Shared>,
    ) -> Self {
        let mut senders = BTreeMap::new();
        let mut ready = BTreeMap::new();
        for cap in wanted {
            let (tx, rx) = Ready::channel();
            senders.insert(cap.clone(), tx);
            ready.insert(cap.clone(), rx);
        }
        Self {
            plan,
            shared,
            timings: Arc::new(Mutex::new(BTreeMap::new())),
            ready,
            senders,
        }
    }

    /// Starts the task for `cap`, waiting on what it inherits from.
    pub(super) fn spawn(&mut self, cap: &CapName) -> Option<AbortHandle> {
        let setup = self.plan.setup(cap)?;
        let result = self.senders.remove(cap)?;
        let waits = self
            .plan
            .inherits(cap)
            .into_iter()
            .filter_map(|dep| self.ready.get(&dep).map(|rx| (dep, rx.clone())))
            .collect();
        let task = SetupTask {
            capability: cap.clone(),
            setup: Arc::clone(setup),
            waits,
            shared: Arc::clone(&self.shared),
            result,
            timings: Arc::clone(&self.timings),
        };
        Some(tokio::spawn(task.run()).abort_handle())
    }
}
