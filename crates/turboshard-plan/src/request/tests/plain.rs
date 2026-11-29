//! Properties of requests that can always be planned.

use bolero::check;

use super::*;

#[test]
fn a_plannable_request_plans_and_its_plan_lists_hashes_pools_and_runners() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let request = request.clone().into_plannable();
        let plan = request.plan_shards();
        assert!(plan.is_ok(), "{:?}", plan.err());
        let Ok(plan) = plan else { return };
        assert_eq!(plan.placed_ids().len(), plan.tasks.len());
        assert_eq!(plan.shards.is_empty(), plan.tasks.is_empty());
        let hashed = request
            .tasks
            .iter()
            .filter_map(|(id, task)| Some((id.clone(), task.hash.clone()?)));
        assert_eq!(plan.hashes, hashed.collect());
        assert_eq!(plan.pools.len(), request.pools.len());
        plan.pools
            .iter()
            .zip(&request.pools)
            .for_each(|(used, pool)| {
                let shards = plan
                    .shards
                    .iter()
                    .filter(|s| s.entry.pool == pool.name)
                    .count();
                assert_eq!(used.name, pool.name);
                assert_eq!(used.free, None);
                assert_eq!(used.shards, RunnerCount::from_shards(shards));
                assert_eq!(usize::from(plan.runners_on(&pool.name).0), shards);
            });
    });
}

#[test]
fn a_fixed_fleet_reports_its_free_runners() {
    check!().with_type::<(PlanRequest, FreeRunners)>().for_each(
        |(request, free)| {
            let mut request = request.clone().into_plannable();
            request.pools.iter_mut().for_each(|pool| {
                pool.fleet = FleetKind::Fixed;
                pool.on_full = OnFull::Queue;
                request.free.insert(pool.name.clone(), *free);
            });
            let Ok(plan) = request.plan_shards() else {
                return;
            };
            plan.pools.iter().for_each(|used| {
                assert_eq!(used.free, Some(*free));
            });
        },
    );
}
