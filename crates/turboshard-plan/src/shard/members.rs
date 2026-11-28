//! The units of one draft, and what they add up to.

use std::collections::BTreeSet;

use super::draft::ShardDraft;
use crate::names::CapName;
use crate::task::TaskKey;
use crate::units::ShardUnit;

/// The units a draft holds.
pub(super) struct DraftMembers<'u>(Vec<&'u ShardUnit>);

impl<'u> DraftMembers<'u> {
    /// The draft's units, looked up in the plan's.
    pub(super) fn from_draft(
        draft: &ShardDraft<'_>,
        units: &'u [ShardUnit],
    ) -> Self {
        let held = draft.units.iter().filter_map(|at| units.get(*at));
        Self(held.collect())
    }

    /// The setup capabilities the units need.
    pub(super) fn setup_caps(&self) -> BTreeSet<CapName> {
        let setups = self.0.iter().flat_map(|unit| unit.setup.iter());
        setups.cloned().collect()
    }

    /// Positions of every task that runs, prerequisites included.
    pub(super) fn run_positions(&self) -> BTreeSet<usize> {
        let runs = self.0.iter().flat_map(|unit| unit.runs.iter());
        runs.copied().collect()
    }

    /// The planned tasks, sorted by id.
    pub(super) fn planned_keys(&self) -> Vec<TaskKey> {
        let tasks = self.0.iter().flat_map(|unit| unit.tasks.iter());
        let mut planned: Vec<TaskKey> = tasks.cloned().collect();
        planned.sort();
        planned
    }
}
