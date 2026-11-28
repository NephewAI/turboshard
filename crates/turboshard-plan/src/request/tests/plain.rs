//! Properties of requests that can always be planned.

use bolero::check;

use super::*;

#[test]
fn a_request_without_host_needs_pins_refusals_or_caps_always_plans() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let request = request.clone().into_plannable();
        let plan = request.plan_shards();
        assert!(plan.is_ok(), "{:?}", plan.err());
        let Ok(plan) = plan else { return };
        assert_eq!(plan.placed_ids().len(), plan.tasks.len());
        assert_eq!(plan.shards.is_empty(), plan.tasks.is_empty());
    });
}

#[test]
fn the_plan_lists_every_hash_and_every_pools_use() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let request = request.clone().into_plannable();
        let Ok(plan) = request.plan_shards() else {
            return;
        };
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
                let shards =
                    plan.shards.iter().filter(|s| s.entry.pool == pool.name);
                assert_eq!(used.name, pool.name);
                assert_eq!(used.free, None);
                assert_eq!(
                    used.shards,
                    RunnerCount::from_shards(shards.count())
                );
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

#[test]
fn the_runners_of_a_group_are_the_shards_it_got() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let Ok(plan) = request.clone().into_plannable().plan_shards() else {
            return;
        };
        let per_group = plan.runners_per_group();
        plan.groups.keys().for_each(|group| {
            let shards =
                RunnerCount::from_shards(plan.group_shards(group).len());
            let listed = per_group.get(group).copied().unwrap_or_default();
            assert_eq!(listed, shards);
        });
        assert!(
            per_group
                .keys()
                .all(|group| plan.groups.contains_key(group))
        );
    });
}
