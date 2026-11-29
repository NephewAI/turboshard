//! The checks over every setup, filling one list of errors.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use turboshard_plan::CapName;

use super::error::{CheckError, CheckErrors};
use super::place::Place;
use super::problem::SetupProblem;
use crate::order::{Cycle, Waits};
use crate::spec::{SetupRecipe, StepId};

/// What the checks learned about setups with no errors.
pub(super) struct Checked {
    /// Each setup's waits.
    pub(super) waits: Waits,
    /// The order to merge exports in.
    pub(super) order: Vec<CapName>,
}

/// The checks over every setup.
pub(super) struct Checker<'r> {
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

impl<'r> Checker<'r> {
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
    pub(super) fn report(&mut self, at: &Place, problem: SetupProblem) {
        self.errors.push(CheckError {
            capability: at.capability.clone(),
            step: at.step.clone(),
            problem,
        });
    }

    /// Checks every setup: its waits and the order, or every error found.
    pub(super) fn run(
        mut self,
        setups: &[SetupRecipe],
    ) -> Result<Checked, CheckErrors> {
        self.own(setups);
        let waits: Waits = setups
            .iter()
            .map(|setup| {
                let reads = self.setup(setup);
                (setup.capability.clone(), self.waits_of(setup, &reads))
            })
            .collect();
        let order = Cycle::order(&waits);
        if let Err(cycle) = &order
            && let Some(first) = cycle.0.first()
        {
            let path = cycle.0.clone();
            self.report(
                &Place::setup(first.clone()),
                SetupProblem::Cycle { path },
            );
        }
        match order {
            Ok(order) if self.errors.is_empty() => Ok(Checked { waits, order }),
            _ => Err(CheckErrors(self.errors)),
        }
    }
}
