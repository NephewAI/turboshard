//! A runner's units before they are numbered and rendered.

use std::cmp::Ordering;

use crate::names::{JobGroup, ShardName};
use crate::pool::RunnerPool;
use crate::units::ShardUnit;

/// A runner's units, before it is numbered and rendered.
pub(crate) struct ShardDraft<'p> {
    /// The pool's position.
    pub(crate) at: usize,
    /// The pool.
    pub(crate) pool: &'p RunnerPool,
    /// The units' positions.
    pub(crate) units: Vec<usize>,
}

/// Where a shard stands in its group.
#[derive(Clone, Copy)]
pub(crate) struct ShardPosition {
    /// Its number, from 1.
    pub(crate) index: u16,
    /// The group's shard count.
    pub(crate) total: usize,
}

impl ShardDraft<'_> {
    /// Orders drafts by pool precedence, config position, then first task.
    pub(crate) fn compare_precedence(
        &self,
        other: &Self,
        units: &[ShardUnit],
    ) -> Ordering {
        let first = |draft: &Self| {
            let units = draft.units.iter().filter_map(|at| units.get(*at));
            units.filter_map(|unit| unit.tasks.first()).min()
        };
        let pools = self
            .pool
            .compare_precedence(other.pool)
            .then(self.at.cmp(&other.at));
        pools.then_with(|| first(self).cmp(&first(other)))
    }
}

impl ShardPosition {
    /// The shard's name: `linux 3/33 · trx`.
    pub(super) fn shard_name(
        self,
        group: &JobGroup,
        pool: &RunnerPool,
    ) -> ShardName {
        let Self { index, total } = self;
        ShardName(format!("{group} {index}/{total} · {}", pool.name))
    }
}
