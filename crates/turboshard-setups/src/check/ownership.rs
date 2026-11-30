//! Which capability's step owns each id, and who waits for whom.

use std::collections::BTreeSet;

use turboshard_plan::CapName;

use super::checker::SetupChecker;
use super::place::CheckPlace;
use super::problem::SetupProblem;
use crate::spec::StepId;
use crate::spec::{SetupBody, SetupRecipe};
use crate::stepspec::StepSpec;

impl SetupChecker<'_> {
    /// The ids a setup's steps own: the capability's name for an action.
    fn collect_owned_ids(setup: &SetupRecipe) -> Vec<StepId> {
        match &setup.body {
            SetupBody::Action(_) => {
                vec![StepId::from(setup.capability.to_string())]
            }
            SetupBody::Steps { steps, post } => steps
                .iter()
                .chain(post)
                .filter_map(|step| StepSpec::from_job(step).ok()?.id)
                .collect(),
        }
    }

    /// Fills the owners, reporting a capability or an id two setups share.
    pub(super) fn record_owners(&mut self, setups: &[SetupRecipe]) {
        for setup in setups {
            let at = CheckPlace::build_setup_place(setup.capability.clone());
            if !self.capabilities.insert(setup.capability.clone()) {
                self.report_problem(&at, SetupProblem::DuplicateCapability);
            }
            for id in Self::collect_owned_ids(setup) {
                match self.owners.get(&id).cloned() {
                    Some(first) => {
                        let problem = SetupProblem::DuplicateId {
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

    /// What a setup waits for: its `after`, and who owns the steps it reads.
    pub(super) fn collect_setup_waits(
        &mut self,
        setup: &SetupRecipe,
        reads: &BTreeSet<StepId>,
    ) -> BTreeSet<CapName> {
        let at = CheckPlace::build_setup_place(setup.capability.clone());
        let mut waits = BTreeSet::new();
        for name in &setup.after {
            if self.capabilities.contains(name) {
                waits.insert(name.clone());
            } else {
                self.report_problem(
                    &at,
                    SetupProblem::UnknownAfter { name: name.clone() },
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
                        SetupProblem::UnknownStep { id: id.clone() },
                    );
                }
            }
        }
        waits
    }
}
