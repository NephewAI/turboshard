//! The setups, checked, with the order they wait in.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::Arc;

use turboshard_plan::CapName;

use super::checker::Checker;
use super::error::CheckErrors;
use super::prepared::Prepared;
use crate::actions::setups::order::Waits;
use crate::actions::setups::spec::Setup;

/// The setups, checked, with the order they wait in.
#[derive(Debug)]
pub struct SetupPlan {
    /// The setups by capability.
    setups: BTreeMap<CapName, Arc<Setup>>,
    /// Each setup's waits.
    waits: Waits,
    /// The order to merge exports in.
    order: Vec<CapName>,
}

impl SetupPlan {
    /// Checks every setup against the repository at `root`; no shard has run.
    ///
    /// # Examples
    ///
    /// ```
    /// use turboshard::actions::setups::SetupPlan;
    ///
    /// let plan = SetupPlan::check(Vec::new(), std::path::Path::new("."));
    /// assert!(plan.is_ok());
    /// ```
    pub fn check(setups: Vec<Setup>, root: &Path) -> Result<Self, CheckErrors> {
        let prepared: Vec<Prepared<'_>> =
            setups.iter().map(Prepared::of).collect();
        let mut checker = Checker::new(root);
        checker.own(&prepared);
        let mut waits = Waits::new();
        for each in &prepared {
            let reads = checker.setup(each);
            let own = &each.setup.capability;
            waits.insert(own.clone(), checker.waits_of(each, &reads));
        }
        let order = checker.finish(&waits)?;
        let setups = setups
            .into_iter()
            .map(|setup| (setup.capability.clone(), Arc::new(setup)))
            .collect();
        Ok(Self {
            setups,
            waits,
            order,
        })
    }

    /// The setup for a capability, if it has one.
    #[must_use]
    pub fn setup(&self, capability: &CapName) -> Option<&Arc<Setup>> {
        self.setups.get(capability)
    }

    /// The capabilities that have setups, in the order exports merge.
    #[must_use]
    pub fn order(&self) -> &[CapName] {
        &self.order
    }

    /// The setups a capability's setup waits for.
    #[must_use]
    pub fn waits_for(&self, capability: &CapName) -> BTreeSet<CapName> {
        self.waits.get(capability).cloned().unwrap_or_default()
    }

    /// The capabilities among `needs` that have setups, and all they wait for.
    #[must_use]
    pub fn closure(&self, needs: &BTreeSet<CapName>) -> BTreeSet<CapName> {
        let mut all = BTreeSet::new();
        let mut todo: Vec<CapName> = needs
            .iter()
            .filter(|cap| self.setups.contains_key(*cap))
            .cloned()
            .collect();
        while let Some(next) = todo.pop() {
            if all.insert(next.clone()) {
                todo.extend(self.waits_for(&next));
            }
        }
        all
    }

    /// Every setup `capability` waits for, directly or not, in merge order.
    #[must_use]
    pub fn inherits(&self, capability: &CapName) -> Vec<CapName> {
        let mut seen = BTreeSet::new();
        let mut todo: Vec<CapName> =
            self.waits_for(capability).into_iter().collect();
        while let Some(next) = todo.pop() {
            if seen.insert(next.clone()) {
                todo.extend(self.waits_for(&next));
            }
        }
        self.order
            .iter()
            .filter(|cap| seen.contains(*cap))
            .cloned()
            .collect()
    }
}
