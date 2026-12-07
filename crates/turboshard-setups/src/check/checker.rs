//! This module holds the checker that walks every setup and collects the errors
//! it finds.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use turboshard_plan::CapName;

use super::error::{CheckError, CheckErrors};
use super::place::CheckPlace;
use super::plan::SetupPlan;
use crate::InvalidSetupError;
use crate::check::recipe::SetupRecipe;
use crate::check::waits::SetupWaits;
use turboshard_config::StepId;

/// Walks every setup of a plan and collects the problems it finds into one
/// list.
pub(super) struct SetupChecker<'r> {
    /// The repository root, under which local actions live.
    pub(super) root: &'r Path,
    /// The problems found so far.
    pub(super) errors: Vec<CheckError>,
    /// The capability that owns each step id.
    pub(super) owners: BTreeMap<StepId, CapName>,
    /// The capabilities that have a setup.
    pub(super) capabilities: BTreeSet<CapName>,
    /// The local action directories that were already checked, so each is
    /// checked once.
    pub(super) seen: BTreeSet<PathBuf>,
}

impl<'r> SetupChecker<'r> {
    /// Creates a checker for setups whose local actions live under `root`.
    pub(super) fn new(root: &'r Path) -> Self {
        Self {
            root,
            errors: Vec::new(),
            owners: BTreeMap::new(),
            capabilities: BTreeSet::new(),
            seen: BTreeSet::new(),
        }
    }

    /// Records a problem found at a place in a setup.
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

    /// Checks every setup, returning the plan with its wait order or every
    /// error found.
    pub(super) fn run_checks(
        mut self,
        setups: Vec<SetupRecipe>,
    ) -> Result<SetupPlan, CheckErrors> {
        self.record_owners(&setups);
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
                Ok(SetupPlan::new(setups, waits, order))
            }
            _ => Err(CheckErrors(self.errors)),
        }
    }
}
