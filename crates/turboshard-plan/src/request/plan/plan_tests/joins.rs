//! Property tests for which tasks share a unit and what a unit costs.

use std::collections::BTreeSet;
use std::time::Duration;

use bolero::check;

use super::*;
use crate::duration::sum_saturating;
use crate::shards::plan::PlannedTask;

#[test]
fn without_a_shared_prerequisite_a_unit_is_one_package_or_one_task() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let units = UnitRules {
            shared_prerequisite_seconds: Duration::ZERO,
            ..request.units
        };
        let request = PlanRequest {
            units,
            ..request.clone()
        };
        let Some((_, plan)) = request.solve_repaired() else {
            return;
        };
        plan.units.iter().for_each(|unit| {
            let packages: BTreeSet<_> =
                unit.tasks.iter().map(|id| &id.package).collect();
            let joined = units.same_package == SamePackage::Join;
            assert_eq!(packages.len(), 1);
            assert!(joined || unit.tasks.len() == 1);
        });
    });
}

#[test]
fn same_package_dependencies_with_the_same_host_needs_share_a_shard() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let units = UnitRules {
            same_package: SamePackage::Join,
            ..request.units
        };
        let request = PlanRequest {
            units,
            ..request.with_selection(SelectRun::Misses, UncacheableRule::Always)
        };
        let Some((request, plan)) = request.solve_repaired() else {
            return;
        };
        let plan = &plan;
        let pairs = plan.tasks.iter().flat_map(|task| {
            let own = request.tasks.find_task(&task.id).into_iter();
            let deps = own.flat_map(|own| request.dependency_ids(own));
            let same = deps.filter(|dep| dep.package == task.id.package);
            same.filter_map(|dep| plan.planned_tasks(dep))
                .map(move |other| (task, other))
        });
        let alike = pairs.filter(|(task, other)| {
            request.host_needs(task) == request.host_needs(other)
        });
        alike.for_each(|(task, other)| assert_eq!(task.unit, other.unit));
    });
}

#[test]
fn tasks_sharing_a_prerequisite_heavier_than_the_limit_share_a_unit() {
    check!()
        .with_type::<(u16, Option<u16>)>()
        .for_each(|(weight, limit)| {
            let weight = Duration::from_secs(u64::from(*weight));
            let limit =
                Duration::from_secs(u64::from(limit.unwrap_or_default()));
            let request = PlanRequest::sharing_a_prerequisite(weight, limit);
            let Ok(plan) = request.plan_shards() else {
                return;
            };
            let units: Vec<_> =
                plan.tasks.iter().map(|task| task.unit).collect();
            let together = plan.units.iter().any(|unit| unit.tasks.len() == 2);
            assert_eq!(units.len(), 2);
            assert_eq!(together, limit > Duration::ZERO && weight > limit);
        });
}

#[test]
fn a_units_duration_counts_each_task_it_runs_once() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let Some((request, plan)) =
            request.keeping_every_task().solve_repaired()
        else {
            return;
        };
        plan.units.iter().for_each(|unit| {
            let waited =
                unit.tasks.iter().flat_map(|id| request.waited_ids(id));
            let runs: BTreeSet<&TaskKey> =
                waited.filter(|id| request.is_scripted(id)).collect();
            let planned: Vec<&PlannedTask> = runs
                .iter()
                .filter_map(|id| plan.planned_tasks(id))
                .collect();
            let time =
                sum_saturating(planned.iter().map(|task| task.weight.duration));
            assert_eq!(planned.len(), runs.len());
            assert_eq!(unit.duration, time);
        });
    });
}
