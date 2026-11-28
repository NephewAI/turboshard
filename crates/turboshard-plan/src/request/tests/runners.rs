//! Properties of how many runners each pool gives.

use std::collections::BTreeMap;

use bolero::check;

use super::*;

#[test]
fn a_max_is_never_passed_and_a_group_never_exceeds_what_it_wanted() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let Some((request, plan)) = request.solve_repaired() else {
            return;
        };
        let limit = request.max.map_or(256, MaxRunners::as_count);
        plan.runners_per_group().into_iter().for_each(
            |(group, RunnerCount(shards))| {
                let wanted =
                    plan.groups.get(&group).map(|summary| summary.wanted);
                assert!(shards <= limit);
                assert!(
                    wanted.is_some_and(|RunnerCount(wanted)| shards <= wanted)
                );
            },
        );
    });
}

#[test]
fn free_runners_decide_how_many_a_fixed_fleet_takes() {
    check!().with_type::<(PlanRequest, FreeRunners)>().for_each(
        |(request, free)| {
            let Some((mut request, _)) = request.solve_repaired() else {
                return;
            };
            let Some(pool) = request.pools.first_mut() else {
                return;
            };
            pool.fleet = FleetKind::Fixed;
            let name = pool.name.clone();
            request.free = BTreeMap::from([(name.clone(), *free)]);
            let Ok(plan) = request.plan_shards() else {
                return;
            };
            let placed =
                plan.shards.iter().filter(|shard| shard.pool.0 == 0).count();
            assert!(placed <= usize::from(free.0) || plan.queues_on(&name));
        },
    );
}

#[test]
fn a_group_wanting_more_than_the_matrix_holds_warns_and_stays_under_256() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let heavy = request.weigh_all_at(DurationSeconds(4_000_000));
        let Some((_, plan)) = heavy.solve_repaired() else {
            return;
        };
        let warned = plan
            .notes
            .iter()
            .any(|note| matches!(note, PlanNote::MatrixFull { .. }));
        assert_eq!(warned, !plan.tasks.is_empty() || !plan.left.is_empty());
        assert!(
            plan.runners_per_group()
                .values()
                .all(|count| count.0 <= 256)
        );
        assert!(plan.groups.values().all(|summary| summary.wanted.0 <= 256));
        heavy.pools.iter().for_each(|pool| {
            let on_pool = |note: &PlanNote| match note {
                PlanNote::Queued { pool: name, .. } => *name == pool.name,
                PlanNote::MatrixFull { .. } => false,
            };
            let queued = plan.notes.iter().any(on_pool);
            assert_eq!(plan.queues_on(&pool.name), queued);
        });
    });
}

#[test]
fn full_fixed_fleets_queue_or_fail_as_on_full_says() {
    check!().with_type::<(PlanRequest, OnFull)>().for_each(
        |(request, on_full)| {
            let Some((mut request, _)) =
                request.without_defer().solve_repaired()
            else {
                return;
            };
            request.pools.iter_mut().for_each(|pool| {
                pool.fleet = FleetKind::Fixed;
                pool.on_full = *on_full;
            });
            request.free.clear();
            match (on_full, request.plan_shards()) {
                (OnFull::Fail, Ok(plan)) => assert!(plan.tasks.is_empty()),
                (OnFull::Queue, Ok(plan)) => {
                    assert!(
                        plan.shards
                            .iter()
                            .all(|shard| plan.queues_on(&shard.entry.pool))
                    );
                }
                (_, Err(error)) => {
                    assert_eq!(error.error_kind(), ErrorKind::Routing);
                }
            }
        },
    );
}
