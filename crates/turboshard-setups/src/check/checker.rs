//! This module holds the checker that walks every setup and collects the errors
//! it finds.

use std::collections::{BTreeMap, BTreeSet};

use turboshard_plan::CapName;

use super::error::{CheckError, CheckErrors};
use super::place::CheckPlace;
use super::plan::{SetupPlan, SetupSteps};
use crate::InvalidSetupError;
use crate::check::recipe::SetupRecipe;
use crate::check::waits::{SetupCycle, SetupWaits};
use turboshard_config::StepId;

/// A setup whose steps converted, with what the checks learned about it.
pub(super) struct CheckedSetup {
    /// The capability that the setup provides.
    pub(super) capability: CapName,
    /// Capabilities whose setups start before this one.
    pub(super) after: BTreeSet<CapName>,
    /// The ids that the expressions of the setup read as `steps.<id>`.
    pub(super) reads: BTreeSet<StepId>,
    /// The converted steps and post steps.
    pub(super) steps: SetupSteps,
}

/// Walks every setup of a plan and collects the problems it finds into one
/// list.
#[derive(Default)]
pub(super) struct SetupChecker {
    /// The problems found so far.
    pub(super) errors: Vec<CheckError>,
    /// The capability that owns each step id.
    pub(super) owners: BTreeMap<StepId, CapName>,
}

impl SetupChecker {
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
        let checked: Vec<CheckedSetup> = setups
            .into_iter()
            .map(|setup| self.check_setup(setup))
            .collect();
        self.record_owners(&checked);
        let waits: SetupWaits = checked
            .iter()
            .map(|setup| {
                let waits = self.collect_setup_waits(setup, &checked);
                (setup.capability.clone(), waits)
            })
            .collect();
        let order = waits.order_setups();
        if let Err(SetupCycle(path)) = &order
            && let Some(first) = path.first()
        {
            self.report_problem(
                &CheckPlace::from(first.clone()),
                InvalidSetupError::SetupCycle { path: path.clone() },
            );
        }
        match order {
            Ok(order) if self.errors.is_empty() => {
                let steps = checked
                    .into_iter()
                    .map(|setup| (setup.capability, setup.steps));
                Ok(SetupPlan::new(steps, waits, order))
            }
            _ => Err(CheckErrors(self.errors)),
        }
    }
}
