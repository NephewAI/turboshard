//! Properties of the units and what they need.

use std::collections::BTreeSet;

use bolero::check;

use super::*;

#[test]
fn a_task_needs_its_tags_and_those_of_its_missed_prerequisites() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let Some((request, plan)) = request.solve_repaired() else {
            return;
        };
        plan.tasks.iter().for_each(|task| {
            let needs: BTreeSet<CapName> = task.needs.iter().cloned().collect();
            assert_eq!(needs, request.tagged_needs(&task.id));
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
fn a_units_eligible_pools_are_the_pools_that_fit_every_member() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let asked = request.tasks.iter().map(|(id, _)| id.clone()).collect();
        let asked = PlanRequest {
            explain: asked,
            ..request.clone()
        };
        let Some((request, plan)) = asked.solve_repaired() else {
            return;
        };
        let explained = plan.explanations.iter().filter_map(|explanation| {
            Some((explanation, plan.planned_tasks(&explanation.task)?))
        });
        explained.for_each(|(explanation, task)| {
            let members = plan.unit_members(task);
            let pools = request.pools.iter().enumerate();
            let fitting =
                pools.filter(|(at, _)| request.pool_fits(*at, &members));
            let names: Vec<&str> =
                fitting.map(|(_, pool)| pool.name.0.as_str()).collect();
            let wanted = format!("eligible pools: {}", names.join(" "));
            assert_eq!(explanation.reason_text(PlanStep::Eligible), wanted);
        });
    });
}

#[test]
fn units_partition_the_tasks_and_hold_one_set_of_host_needs() {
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
        let sizes: usize = plan.units.iter().map(|unit| unit.tasks.len()).sum();
        assert_eq!(sizes, plan.tasks.len());
        let firsts: Vec<_> =
            plan.units.iter().map(|unit| unit.tasks.first()).collect();
        assert!(firsts.is_sorted());
        plan.shards.iter().for_each(|shard| {
            let units = shard.units.iter().filter_map(|at| plan.units.get(*at));
            let tasks: BTreeSet<&TaskKey> =
                units.flat_map(|unit| &unit.tasks).collect();
            assert_eq!(tasks, shard.planned.iter().collect::<BTreeSet<_>>());
        });
    });
}
