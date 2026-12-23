//! The number of runners that each job group wants, from the formula, the cap
//! and the shard count.

use std::collections::BTreeMap;

use super::ShardPlacer;
use super::group_load::GroupLoad;
use crate::duration::round_up_seconds;
use crate::error::PlanError;
use crate::names::JobGroup;
use crate::plan_note::PlanNote;
use crate::request::plan::PlanRequest;
use crate::runners::max::MATRIX_LIMIT;
use crate::runners::routing::RoutingClass;
use crate::shards::count::ShardCount;

/// The number of runners each job group wants.
pub(super) type GroupWants = BTreeMap<JobGroup, usize>;

impl GroupLoad {
    /// Counts the runners that the work of each group fills, within the cap,
    /// however many classes it has. A group whose count has no formula is left
    /// out.
    pub(super) fn count_filled_runners(
        classes: &[RoutingClass],
        request: &PlanRequest,
    ) -> GroupWants {
        let limit = u16::from(request.max.unwrap_or(MATRIX_LIMIT));
        let loads = Self::sum_group_loads(classes).into_iter();
        loads
            .filter_map(|(group, load)| {
                let formula = load.count_on_best_pool(classes, group, request);
                let shards = request.shards;
                let wanted = shards.want_runners(formula, 1, load.units)?;
                Some((group.clone(), wanted.min(usize::from(limit))))
            })
            .collect()
    }
}

impl ShardPlacer<'_> {
    /// Decides how many runners each group wants, within the cap and the least
    /// work per runner, and warns when the matrix is full.
    pub(super) fn group_wants(
        &mut self,
        request: &PlanRequest,
    ) -> Result<GroupWants, PlanError> {
        let (cap, shards) = (request.max, request.shards);
        let limit = cap.unwrap_or(MATRIX_LIMIT);
        let loads = GroupLoad::sum_group_loads(self.classes);
        loads.into_iter().try_fold(
            GroupWants::new(),
            |mut wants, (group, load)| {
                load.check_fits(group, limit)?;
                let formula =
                    load.count_on_best_pool(self.classes, group, request);
                let full = formula.filter(|n| {
                    shards == ShardCount::Auto
                        && cap.is_none()
                        && n.exceeds_matrix()
                });
                self.notes.extend(full.map(|wanted| PlanNote::MatrixFull {
                    group: group.clone(),
                    wanted,
                    planned: round_up_seconds(load.time),
                }));
                let ceiling = usize::from(u16::from(limit));
                let wanted =
                    shards.want_runners(formula, load.classes, load.units);
                wants.extend(wanted.map(|n| (group.clone(), n.min(ceiling))));
                Ok(wants)
            },
        )
    }
}
