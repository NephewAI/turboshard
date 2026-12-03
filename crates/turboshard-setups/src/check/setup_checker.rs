//! The checks over every setup, filling one list of errors.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use turboshard_plan::CapName;

use super::check_error::{CheckError, CheckErrors};
use super::check_place::CheckPlace;
use super::invalid_setup_error::InvalidSetupError;
use crate::setup_recipe::SetupRecipe;
use crate::setup_waits::SetupWaits;
use crate::step_id::StepId;

/// What the checks learned about setups with no errors.
pub(super) struct CheckedSetups {
    /// Each setup's waits.
    pub(super) waits: SetupWaits,
    /// The order to merge exports in.
    pub(super) order: Vec<CapName>,
}

/// The checks over every setup.
pub(super) struct SetupChecker<'r> {
    /// The repository's root, where local actions live.
    pub(super) root: &'r Path,
    /// What has been found.
    pub(super) errors: Vec<CheckError>,
    /// Which capability's step owns each id.
    pub(super) owners: BTreeMap<StepId, CapName>,
    /// The capabilities that have setups.
    pub(super) capabilities: BTreeSet<CapName>,
    /// Local actions already checked.
    pub(super) seen: BTreeSet<PathBuf>,
}

impl<'r> SetupChecker<'r> {
    /// A checker for setups whose local actions live under `root`.
    pub(super) fn new(root: &'r Path) -> Self {
        Self {
            root,
            errors: Vec::new(),
            owners: BTreeMap::new(),
            capabilities: BTreeSet::new(),
            seen: BTreeSet::new(),
        }
    }

    /// Records a problem at a place.
    pub(super) fn report_problem(
        &mut self,
        at: &CheckPlace,
        problem: InvalidSetupError,
    ) {
        self.errors.push(CheckError {
            capability: at.capability.clone(),
            step: at.step.clone(),
            problem,
        });
    }

    /// Checks every setup: its waits and the order, or every error found.
    pub(super) fn run_checks(
        mut self,
        setups: &[SetupRecipe],
    ) -> Result<CheckedSetups, CheckErrors> {
        self.record_owners(setups);
        let waits: SetupWaits = setups
            .iter()
            .map(|setup| {
                let reads = self.check_setup(setup);
                (
                    setup.capability.clone(),
                    self.collect_setup_waits(setup, &reads),
                )
            })
            .collect();
        let order = waits.order_setups();
        if let Err(cycle) = &order
            && let Some(first) = cycle.0.first()
        {
            let path = cycle.0.clone();
            self.report_problem(
                &CheckPlace::from(first.clone()),
                InvalidSetupError::SetupCycle { path },
            );
        }
        match order {
            Ok(order) if self.errors.is_empty() => {
                Ok(CheckedSetups { waits, order })
            }
            _ => Err(CheckErrors(self.errors)),
        }
    }
}
