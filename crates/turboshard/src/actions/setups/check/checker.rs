//! The checks over every setup.

use std::collections::BTreeSet;
use std::path::Path;

use turboshard_plan::CapName;

use super::actions::Actions;
use super::error::CheckErrors;
use super::findings::Findings;
use super::ownership::Ownership;
use super::pinning::Pinning;
use super::place::Place;
use super::prepared::Prepared;
use super::scan::{Scan, Scope};
use crate::actions::setups::order::Waits;
use crate::actions::setups::spec::{SetupBody, StepId};
use crate::actions::setups::stepspec::Bareness;

/// The checks over every setup.
pub(super) struct Checker<'r> {
    /// What has been found.
    findings: Findings,
    /// Which capability's step owns each id.
    ownership: Ownership,
    /// The actions the setups use.
    actions: Actions<'r>,
}

impl<'r> Checker<'r> {
    /// A checker for setups whose local actions live under `root`.
    pub(super) fn new(root: &'r Path) -> Self {
        Self {
            findings: Findings::default(),
            ownership: Ownership::default(),
            actions: Actions::new(root),
        }
    }

    /// Fills the step owners, reporting an id two setups share.
    pub(super) fn own(&mut self, prepared: &[Prepared<'_>]) {
        self.ownership.own(prepared, &mut self.findings);
    }

    /// What a setup waits for: its `after`, and who owns the steps it reads.
    pub(super) fn waits_of(
        &mut self,
        each: &Prepared<'_>,
        reads: &BTreeSet<StepId>,
    ) -> BTreeSet<CapName> {
        self.ownership.waits_of(each, reads, &mut self.findings)
    }

    /// The order, or the errors found, cycles included.
    pub(super) fn finish(
        self,
        waits: &Waits,
    ) -> Result<Vec<CapName>, CheckErrors> {
        self.findings.conclude(waits)
    }

    /// Checks one setup, returning the ids its expressions read.
    pub(super) fn setup(
        &mut self,
        prepared: &Prepared<'_>,
    ) -> BTreeSet<StepId> {
        let at = prepared.place();
        let mut scan = Scan::default();
        match &prepared.setup.body {
            SetupBody::Action(used) => {
                let with = used.with.values().map(AsRef::<str>::as_ref);
                let env = used.env.values().map(AsRef::<str>::as_ref);
                for text in with.chain(env) {
                    scan.text(text, Bareness::Wrapped, Scope::Config);
                }
                self.actions.action_ref(&at, &used.uses, &mut self.findings);
            }
            SetupBody::Steps(_) => self.steps(&at, prepared, &mut scan),
        }
        self.findings.report_all(&at, scan.problems);
        scan.reads
    }

    /// Checks the steps of a config setup.
    fn steps(&mut self, at: &Place, prepared: &Prepared<'_>, scan: &mut Scan) {
        for (index, step) in prepared.steps.iter().enumerate() {
            match step {
                Err(reason) => {
                    let label =
                        StepId::from(format!("#{}", index.saturating_add(1)));
                    let problem = super::problem::Problem::Unsupported {
                        reason: reason.clone(),
                    };
                    self.findings.report(&at.at(label), problem);
                }
                Ok(step) => {
                    let at = at.at(step.label(index));
                    let mut own = Scan::default();
                    own.step(step, Scope::Config);
                    scan.reads.extend(own.reads);
                    self.findings.report_all(&at, own.problems);
                    self.actions.uses(
                        &at,
                        step,
                        Pinning::Required,
                        &mut self.findings,
                    );
                }
            }
        }
    }
}
