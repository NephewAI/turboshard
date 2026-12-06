//! The setups, checked, with the order they wait in.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::Arc;

use turboshard_plan::CapName;

use super::check_error::CheckErrors;
use super::setup_checker::SetupChecker;
use crate::setup_recipe::SetupRecipe;
use crate::setup_waits::SetupWaits;

/// The setups, checked, with the order they wait in.
#[derive(Debug)]
pub struct SetupPlan {
    /// The setups by capability.
    setups: BTreeMap<CapName, Arc<SetupRecipe>>,
    /// Each setup's waits.
    waits: SetupWaits,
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
        SetupChecker::new(root).run_checks(setups)
    }

    /// A plan of setups the checks passed, with their waits and merge order.
    pub(super) fn new(
        setups: Vec<SetupRecipe>,
        waits: SetupWaits,
        order: Vec<CapName>,
    ) -> Self {
        let setups = setups
            .into_iter()
            .map(|setup| (setup.capability.clone(), Arc::new(setup)))
            .collect();
        Self {
            setups,
            waits,
            order,
        }
    }

    /// The setup for a capability, if it has one.
    pub(crate) fn setup_for(
        &self,
        capability: &CapName,
    ) -> Option<&Arc<SetupRecipe>> {
        self.setups.get(capability)
    }

    /// The capabilities that have setups, in the order exports merge.
    pub(crate) fn merge_order(&self) -> &[CapName] {
        &self.order
    }

    /// The needed setups and their waits, less the `provided` ones.
    pub(crate) fn resolve_needed_setups(
        &self,
        needs: &BTreeSet<CapName>,
        provided: &BTreeSet<CapName>,
    ) -> BTreeSet<CapName> {
        let known = needs.iter().filter(|cap| self.setups.contains_key(*cap));
        self.waits.collect_waited_setups(known.cloned(), provided)
    }

    /// Every setup `capability` waits for, directly or not, in merge order.
    pub(crate) fn collect_transitive_waits(
        &self,
        capability: &CapName,
    ) -> Vec<CapName> {
        let waits = self.waits.waits_of(capability).into_iter().flatten();
        let waited = self
            .waits
            .collect_waited_setups(waits.cloned(), &BTreeSet::new());
        self.order
            .iter()
            .filter(|cap| waited.contains(*cap))
            .cloned()
            .collect()
    }
}
