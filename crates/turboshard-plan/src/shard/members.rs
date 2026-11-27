//! The units of one draft, and what they add up to.

use std::collections::BTreeSet;

use super::draft::Draft;
use crate::names::CapName;
use crate::task::TaskKey;
use crate::units::UnitData;

/// The units a draft holds.
pub(super) struct Members<'u>(Vec<&'u UnitData>);

impl<'u> Members<'u> {
    /// The draft's units, looked up in the plan's.
    pub(super) fn of(draft: &Draft<'_>, units: &'u [UnitData]) -> Self {
        let held = draft.units.iter().filter_map(|at| units.get(*at));
        Self(held.collect())
    }

    /// The setup capabilities the units need.
    pub(super) fn setup(&self) -> BTreeSet<CapName> {
        let setups = self.0.iter().flat_map(|unit| unit.unit.setup.iter());
        setups.cloned().collect()
    }

    /// Positions of every task that runs, prerequisites included.
    pub(super) fn runs(&self) -> BTreeSet<usize> {
        let runs = self.0.iter().flat_map(|unit| unit.runs.iter());
        runs.copied().collect()
    }

    /// The planned tasks, sorted by id.
    pub(super) fn planned(&self) -> Vec<TaskKey> {
        let tasks = self.0.iter().flat_map(|unit| unit.unit.tasks.iter());
        let mut planned: Vec<TaskKey> = tasks.cloned().collect();
        planned.sort();
        planned
    }
}
