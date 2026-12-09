//! This module holds the checked setups together with the order in which they
//! wait on each other.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::Arc;

use turboshard_plan::CapName;

use super::checker::SetupChecker;
use super::error::CheckErrors;
use crate::check::recipe::SetupRecipe;
use crate::check::waits::SetupWaits;
use crate::runner::spec::StepSpec;

/// The converted steps and post steps of one setup.
#[derive(Debug)]
pub(crate) struct SetupSteps {
    /// The steps of the setup.
    pub(crate) steps: Vec<StepSpec>,
    /// The `post:` steps, which run at the end of the shard.
    pub(crate) post: Vec<StepSpec>,
}

/// # Checked Setup Plan
///
/// The setups of a run after the static checks passed, with each setup's waits
/// and the order in which their exports merge.
#[derive(Debug)]
pub struct SetupPlan {
    /// The setups by the capability they provide.
    setups: BTreeMap<CapName, Arc<SetupSteps>>,
    /// The capabilities that each setup waits for.
    waits: SetupWaits,
    /// The capabilities that have setups, in the order in which their exports
    /// merge.
    order: Vec<CapName>,
}

impl SetupPlan {
    /// Checks every setup against the repository at `root` before any shard
    /// runs.
    pub fn check_setups(
        setups: Vec<SetupRecipe>,
        root: &Path,
    ) -> Result<Self, CheckErrors> {
        SetupChecker::new(root).run_checks(setups)
    }

    /// Creates a plan from setups that passed the checks, with their waits and
    /// merge order.
    pub(super) fn new(
        setups: impl Iterator<Item = (CapName, SetupSteps)>,
        waits: SetupWaits,
        order: Vec<CapName>,
    ) -> Self {
        let setups = setups
            .map(|(capability, steps)| (capability, Arc::new(steps)))
            .collect();
        Self {
            setups,
            waits,
            order,
        }
    }

    /// Returns the setup for a capability, or `None` when the capability has no
    /// setup.
    pub(crate) fn setup_for(
        &self,
        capability: &CapName,
    ) -> Option<&Arc<SetupSteps>> {
        self.setups.get(capability)
    }

    /// Returns the capabilities that have setups, in the order in which their
    /// exports merge.
    pub(crate) fn merge_order(&self) -> &[CapName] {
        &self.order
    }

    /// Returns the needed setups and everything they wait for, leaving out the
    /// `provided` ones.
    pub(crate) fn resolve_needed_setups(
        &self,
        needs: &BTreeSet<CapName>,
        provided: &BTreeSet<CapName>,
    ) -> BTreeSet<CapName> {
        let known = needs.iter().filter(|cap| self.setups.contains_key(*cap));
        self.waits.collect_waited_setups(known.cloned(), provided)
    }

    /// Returns every setup that `capability` waits for, directly or not, in
    /// merge order.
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
