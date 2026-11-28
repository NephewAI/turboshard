//! How many runners each job group wants.

use std::collections::BTreeMap;

use super::RunnerPlacement;
use crate::max::{MATRIX_LIMIT, MaxRunners};
use crate::names::JobGroup;
use crate::note::PlanNote;
use crate::runner_count::RunnerCount;
use crate::time::{DurationMillis, DurationSeconds};

/// A group's planned milliseconds and its number of classes.
type GroupLoad = (u64, usize);

/// Runners each group wants, and the notes the formula left.
pub(super) struct GroupWants {
    /// Runners each group may have.
    pub(super) by_group: BTreeMap<JobGroup, usize>,
    /// Warnings so far.
    pub(super) notes: Vec<PlanNote>,
}

impl GroupWants {
    /// The formula, at least one runner per class, within the cap.
    pub(super) fn from_placement(
        placement: &RunnerPlacement,
        cap: Option<MaxRunners>,
    ) -> Self {
        let by_load = placement.classes.iter().fold(
            BTreeMap::<&JobGroup, GroupLoad>::new(),
            |mut by_load, class| {
                let (time, classes) = by_load.entry(&class.group).or_default();
                *time = time.saturating_add(class.duration.0);
                *classes = classes.saturating_add(1);
                by_load
            },
        );
        let ceiling = usize::from(cap.unwrap_or(MATRIX_LIMIT).as_count());
        let empty = Self {
            by_group: BTreeMap::new(),
            notes: Vec::new(),
        };
        by_load.into_iter().fold(empty, |mut wants, (group, load)| {
            if let Some(wanted) = wants.group_wants(placement, group, load, cap)
            {
                wants.by_group.insert(group.clone(), wanted.min(ceiling));
            }
            wants
        })
    }

    /// What one group's formula wants, with a note when it passes the matrix.
    fn group_wants(
        &mut self,
        placement: &RunnerPlacement,
        group: &JobGroup,
        (time, classes): GroupLoad,
        cap: Option<MaxRunners>,
    ) -> Option<usize> {
        let planned = DurationMillis(time);
        let concurrency = placement.first_choice(group)?.pool.shard.concurrency;
        let formula = RunnerCount::from_formula(planned, concurrency);
        if cap.is_none() && RunnerCount::exceeds_matrix(planned, concurrency) {
            let planned = DurationSeconds::from(planned);
            let group = group.clone();
            self.notes.push(PlanNote::MatrixFull {
                group,
                wanted: formula,
                planned,
            });
        }
        Some(usize::from(formula.0).max(classes))
    }
}
