//! Properties of the units and what they need.

use std::collections::BTreeSet;

use bolero::check;

use super::*;

#[test]
fn a_task_needs_its_tags_and_every_need_traces_back_to_a_tag() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let Some((request, plan)) = request.solve_repaired() else {
            return;
        };
        plan.tasks.iter().for_each(|task| {
            let needs: BTreeSet<CapName> = task.needs.iter().cloned().collect();
            assert!(request.own_needs(&task.id).is_subset(&needs));
            assert!(needs.is_subset(&request.tagged_needs(&task.id)));
        });
    });
}

#[test]
fn a_shard_runs_on_a_pool_that_has_every_host_need_and_refuses_none() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let Some((request, plan)) = request.solve_repaired() else {
            return;
        };
        let shards = plan
            .shards
            .iter()
            .filter_map(|shard| Some((shard, request.pool_of(shard)?)));
        shards.for_each(|(shard, pool)| {
            plan.tasks_of(shard).for_each(|task| {
                let hosts = request.host_needs(task);
                assert!(hosts.iter().all(|need| pool.has.contains(need)));
                assert!(
                    task.needs.iter().all(|need| !pool.refuses.contains(need))
                );
                assert!(
                    request
                        .pins_of(&task.id)
                        .iter()
                        .all(|pin| **pin == pool.name)
                );
            });
        });
    });
}

#[test]
fn a_unit_holds_one_set_of_host_needs_and_a_shard_holds_whole_units() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let Some((request, plan)) = request.solve_repaired() else {
            return;
        };
        let owned = plan
            .tasks
            .iter()
            .filter_map(|task| Some((task, plan.units.get(task.unit.0)?)));
        owned.for_each(|(task, unit)| {
            assert_eq!(request.host_needs(task), unit.host);
            assert!(unit.tasks.contains(&task.id));
        });
        plan.shards.iter().for_each(|shard| {
            let units =
                shard.units.iter().filter_map(|at| plan.units.get(at.0));
            let tasks: BTreeSet<&TaskKey> =
                units.flat_map(|unit| &unit.tasks).collect();
            assert_eq!(tasks, shard.planned.iter().collect::<BTreeSet<_>>());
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
            let own = request.find_task(&task.id).into_iter();
            let deps = own.flat_map(|own| &own.deps);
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
        .with_type::<(DurationSeconds, Option<DurationSeconds>)>()
        .for_each(|(weight, limit)| {
            let limit = limit.unwrap_or_default();
            let request = PlanRequest::sharing_a_prerequisite(*weight, limit);
            let Ok(plan) = request.plan_shards() else {
                return;
            };
            let units: Vec<_> =
                plan.tasks.iter().map(|task| task.unit).collect();
            let together = plan.units.iter().any(|unit| unit.tasks.len() == 2);
            assert_eq!(units.len(), 2);
            assert_eq!(together, limit.0 > 0 && weight.0 > limit.0);
        });
}
