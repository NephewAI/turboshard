//! The setups, checked, with the order they wait in.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::Arc;

use turboshard_plan::CapName;

use super::checker::{Checked, Checker};
use super::error::CheckErrors;
use crate::order::Waits;
use crate::spec::SetupRecipe;

/// The setups, checked, with the order they wait in.
#[derive(Debug)]
pub struct SetupPlan {
    /// The setups by capability.
    setups: BTreeMap<CapName, Arc<SetupRecipe>>,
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
    /// use turboshard_setups::SetupPlan;
    ///
    /// let root = std::path::Path::new(".");
    /// let plan = SetupPlan::check_setups(Vec::new(), root);
    /// assert!(plan.is_ok());
    /// ```
    pub fn check_setups(
        setups: Vec<SetupRecipe>,
        root: &Path,
    ) -> Result<Self, CheckErrors> {
        let Checked { waits, order } = Checker::new(root).run(&setups)?;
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
    pub fn setup_for(&self, capability: &CapName) -> Option<&Arc<SetupRecipe>> {
        self.setups.get(capability)
    }

    /// The capabilities that have setups, in the order exports merge.
    #[must_use]
    pub fn merge_order(&self) -> &[CapName] {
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
