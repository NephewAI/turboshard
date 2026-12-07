//! This module records which capability owns each step id and works out which
//! setups wait for which.

use std::collections::BTreeSet;

use turboshard_plan::CapName;

use super::checker::SetupChecker;
use super::place::CheckPlace;
use crate::InvalidSetupError;
use crate::check::recipe::SetupRecipe;
use crate::runner::spec::StepSpec;
use turboshard_config::StepId;

impl SetupChecker<'_> {
    /// Lists the step ids that a setup's steps and post steps declare.
    fn collect_owned_ids(setup: &SetupRecipe) -> Vec<StepId> {
        setup
            .steps
            .iter()
            .chain(&setup.post)
            .filter_map(|step| StepSpec::from_job(step).ok()?.id)
            .collect()
    }

    /// Fills the id owners, reporting a capability or a step id that two setups
    /// share.
    pub(super) fn record_owners(&mut self, setups: &[SetupRecipe]) {
        for setup in setups {
            let at = CheckPlace::from(setup.capability.clone());
            if !self.capabilities.insert(setup.capability.clone()) {
                self.report_problem(
                    &at,
                    InvalidSetupError::DuplicateCapability,
                );
            }
            for id in Self::collect_owned_ids(setup) {
                match self.owners.get(&id).cloned() {
                    Some(first) => {
                        let problem = InvalidSetupError::DuplicateId {
                            id: id.clone(),
                            first,
                        };
                        self.report_problem(&at.with_step(id.0), problem);
                    }
                    None => {
                        self.owners.insert(id, setup.capability.clone());
                    }
                }
            }
        }
    }

    /// Returns the capabilities that a setup waits for, from its `after` list
    /// and from the owners of the step outputs it reads.
    pub(super) fn collect_setup_waits(
        &mut self,
        setup: &SetupRecipe,
        reads: &BTreeSet<StepId>,
    ) -> BTreeSet<CapName> {
        let at = CheckPlace::from(setup.capability.clone());
        let mut waits = BTreeSet::new();
        for name in &setup.after {
            if self.capabilities.contains(name) {
                waits.insert(name.clone());
            } else {
                self.report_problem(
                    &at,
                    InvalidSetupError::UnknownAfter { name: name.clone() },
                );
            }
        }
        for id in reads {
            match self.owners.get(id).cloned() {
                Some(owner) if owner != setup.capability => {
                    waits.insert(owner);
                }
                Some(_) => {}
                None => {
                    self.report_problem(
                        &at,
                        InvalidSetupError::UnknownStep { id: id.clone() },
                    );
                }
            }
        }
        waits
    }
}
