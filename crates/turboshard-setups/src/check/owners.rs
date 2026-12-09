//! This module records which capability owns each step id and works out which
//! setups wait for which.

use std::collections::BTreeSet;

use turboshard_plan::CapName;

use super::checker::{CheckedSetup, SetupChecker};
use super::place::CheckPlace;
use crate::InvalidSetupError;

impl SetupChecker<'_> {
    /// Fills the id owners, reporting a capability or a step id that two setups
    /// share.
    pub(super) fn record_owners(&mut self, setups: &[CheckedSetup]) {
        for setup in setups {
            let at = CheckPlace::from(setup.capability.clone());
            if !self.capabilities.insert(setup.capability.clone()) {
                self.report_problem(
                    &at,
                    InvalidSetupError::DuplicateCapability,
                );
            }
            let ids = setup
                .steps
                .steps
                .iter()
                .chain(&setup.steps.post)
                .filter_map(|step| step.id.clone());
            for id in ids {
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
        setup: &CheckedSetup,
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
        for id in &setup.reads {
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
