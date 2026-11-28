//! How many runners each job group wants.

use std::collections::BTreeMap;

use super::Placement;
use crate::max::{MATRIX_LIMIT, Max};
use crate::names::JobGroup;
use crate::note::Note;
use crate::runner_count::RunnerCount;
use crate::time::{Milliseconds, Seconds};

/// A group's planned milliseconds and its number of classes.
type GroupLoad = (u64, usize);

/// Runners each group wants, and the notes the formula left.
pub(super) struct Wants {
    /// Runners each group may have.
    pub(super) by_group: BTreeMap<JobGroup, usize>,
    /// Warnings so far.
    pub(super) notes: Vec<Note>,
}

impl Wants {
    /// The formula, at least one runner per class, within the cap.
    pub(super) fn of(placement: &Placement, cap: Option<Max>) -> Self {
        let by_load = placement.classes.iter().fold(
            BTreeMap::<&JobGroup, GroupLoad>::new(),
            |mut by_load, class| {
                let (time, classes) = by_load.entry(&class.group).or_default();
                *time = time.saturating_add(class.duration.0);
                *classes = classes.saturating_add(1);
                by_load
            },
        );
        let ceiling = usize::from(cap.unwrap_or(MATRIX_LIMIT).get());
        let empty = Self {
            by_group: BTreeMap::new(),
            notes: Vec::new(),
        };
        by_load.into_iter().fold(empty, |mut wants, (group, load)| {
            if let Some(wanted) = wants.group(placement, group, load, cap) {
                wants.by_group.insert(group.clone(), wanted.min(ceiling));
            }
            wants
        })
    }

    /// What one group's formula wants, with a note when it passes the matrix.
    fn group(
        &mut self,
        placement: &Placement,
        group: &JobGroup,
        (time, classes): GroupLoad,
        cap: Option<Max>,
    ) -> Option<usize> {
        let planned = Milliseconds(time);
        let concurrency = placement.first_choice(group)?.pool.shard.concurrency;
        let formula = RunnerCount::formula(planned, concurrency);
        if cap.is_none() && RunnerCount::exceeds_matrix(planned, concurrency) {
            let planned = Seconds::from(planned);
            let group = group.clone();
            self.notes.push(Note::MatrixFull {
                group,
                wanted: formula,
                planned,
            });
        }
        Some(usize::from(formula.0).max(classes))
    }
}
