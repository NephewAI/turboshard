//! Which capability's step owns each id, and who waits for whom.

use std::collections::{BTreeMap, BTreeSet};

use turboshard_plan::CapName;

use super::findings::Findings;
use super::prepared::Prepared;
use super::problem::Problem;
use crate::actions::setups::spec::StepId;

/// Which capability's step owns each id, among the capabilities with setups.
#[derive(Default)]
pub(super) struct Ownership {
    /// Which capability's step owns each id.
    owners: BTreeMap<StepId, CapName>,
    /// The capabilities that have setups.
    capabilities: BTreeSet<CapName>,
}

impl Ownership {
    /// Fills the owners, reporting an id two setups share.
    pub(super) fn own(
        &mut self,
        prepared: &[Prepared<'_>],
        findings: &mut Findings,
    ) {
        for each in prepared {
            let capability = &each.setup.capability;
            let at = each.place();
            if !self.capabilities.insert(capability.clone()) {
                findings.report(&at, Problem::DuplicateCapability);
            }
            for id in each.ids() {
                match self.owners.get(&id) {
                    Some(first) => {
                        let problem = Problem::DuplicateId {
                            id: id.clone(),
                            first: first.clone(),
                        };
                        findings.report(&at.at(id), problem);
                    }
                    None => {
                        self.owners.insert(id, capability.clone());
                    }
                }
            }
        }
    }

    /// What a setup waits for: its `after`, and who owns the steps it reads.
    pub(super) fn waits_of(
        &self,
        each: &Prepared<'_>,
        reads: &BTreeSet<StepId>,
        findings: &mut Findings,
    ) -> BTreeSet<CapName> {
        let own = &each.setup.capability;
        let at = each.place();
        let mut waits = BTreeSet::new();
        for name in &each.setup.after {
            if self.capabilities.contains(name) {
                waits.insert(name.clone());
            } else {
                findings
                    .report(&at, Problem::UnknownAfter { name: name.clone() });
            }
        }
        for id in reads {
            match self.owners.get(id) {
                Some(owner) if owner != own => {
                    waits.insert(owner.clone());
                }
                Some(_) => {}
                None => {
                    findings
                        .report(&at, Problem::UnknownStep { id: id.clone() });
                }
            }
        }
        waits
    }
}
