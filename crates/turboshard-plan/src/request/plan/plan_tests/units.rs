//! Property tests for the units and what they need.

use std::collections::BTreeSet;

use bolero::check;

use super::*;

#[test]
fn a_task_needs_at_most_the_tags_of_itself_and_its_missed_prerequisites() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let Some((request, plan)) = request.solve_repaired() else {
            return;
        };
        plan.tasks.iter().for_each(|task| {
            let needs: BTreeSet<CapName> = task.needs.iter().cloned().collect();
            assert!(needs.is_subset(&request.tagged_needs(&task.id)));
        });
    });
}

#[test]
fn a_shard_runs_on_a_pool_that_fits_every_task_it_holds() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let Some((request, plan)) = request.solve_repaired() else {
            return;
        };
        plan.shards.iter().for_each(|shard| {
            let members: Vec<_> = plan.tasks_of(shard).collect();
            assert!(request.pool_fits(shard.pool, &members));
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

#[test]
fn a_shard_needs_every_capability_its_tasks_need() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let Some((request, plan)) = request.solve_repaired() else {
            return;
        };
        plan.shards.iter().for_each(|shard| {
            let before = request.capabilities.before_task_setups();
            let needed: BTreeSet<CapName> = plan
                .tasks_of(shard)
                .flat_map(|task| task.needs.iter())
                .chain(before.map(|(name, _)| name))
                .cloned()
                .collect();
            assert_eq!(shard.needs, needed);
        });
    });
}
