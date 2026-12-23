//! Property tests for how many runners each pool gives.

use std::time::Duration;

use bolero::check;

use super::*;

#[test]
fn a_max_is_never_passed_and_a_group_never_exceeds_what_it_wanted() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let Some((request, plan)) = request.solve_repaired() else {
            return;
        };
        let limit = request.max.map_or(256, u16::from);
        plan.groups.values().for_each(|summary| {
            assert!(summary.shards.0 <= limit);
            assert!(summary.shards <= summary.wanted);
        });
    });
}

#[test]
fn a_group_wanting_more_than_the_matrix_holds_warns_and_stays_under_256() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let mut heavy = request.weigh_all_at(Duration::from_secs(4_000_000));
        heavy.shards = ShardCount::Auto;
        heavy.min_shard_work = Duration::ZERO;
        let Some((_, plan)) = heavy.solve_repaired() else {
            return;
        };
        let warned = plan
            .notes
            .iter()
            .any(|note| matches!(note, PlanNote::MatrixFull { .. }));
        assert_eq!(warned, !plan.tasks.is_empty() || !plan.left.is_empty());
        assert!(plan.groups.values().all(|summary| summary.shards.0 <= 256));
        assert!(plan.groups.values().all(|summary| summary.wanted.0 <= 256));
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
            request.fleets.clear();
            match (on_full, request.plan_shards()) {
                (OnFull::Fail, Ok(plan)) => assert!(plan.tasks.is_empty()),
                (OnFull::Queue, Ok(plan)) => {
                    assert!(
                        plan.shards
                            .iter()
                            .all(|shard| plan.queues_on(&shard.entry.pool))
                    );
                }
                (_, Err(_)) => {}
            }
        },
    );
}

#[test]
fn full_fleets_get_as_many_shards_as_pools_with_room() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let mut full = request.without_defer().into_plannable();
        full.wall_target = None;
        full.pools.iter_mut().for_each(|pool| {
            pool.shard = ShardProfile::default();
            pool.cost = RunnerCost(1.0);
            pool.priority = PoolPriority(0);
            pool.has.clear();
        });
        let mut open = full.clone();
        full.pools.iter_mut().for_each(|pool| {
            pool.fleet = FleetKind::Fixed;
            pool.on_full = OnFull::Queue;
        });
        full.fleets.clear();
        open.pools
            .iter_mut()
            .for_each(|pool| pool.fleet = FleetKind::Unlimited);
        let (Ok(full), Ok(open)) = (full.plan_shards(), open.plan_shards())
        else {
            return;
        };
        assert_eq!(full.shards.len(), open.shards.len());
    });
}

#[test]
fn a_fixed_count_wants_that_many_runners_per_group_up_to_the_max() {
    check!().with_type::<(PlanRequest, MaxRunners)>().for_each(
        |(request, count)| {
            let mut request = request.clone();
            request.shards = ShardCount::Fixed(*count);
            let Some((request, plan)) = request.solve_repaired() else {
                return;
            };
            let limit = request.max.map_or(256, u16::from);
            let floor = u16::from(*count).min(limit);
            plan.groups
                .values()
                .filter(|summary| summary.units.0 > 0)
                .for_each(|summary| {
                    assert!(summary.wanted.0 >= floor);
                    assert!(summary.wanted.0 <= limit);
                });
        },
    );
}

#[test]
fn per_task_wants_one_runner_per_unit_up_to_the_max() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let mut request = request.clone();
        request.shards = ShardCount::PerTask;
        let Some((request, plan)) = request.solve_repaired() else {
            return;
        };
        let limit = u32::from(request.max.map_or(256, u16::from));
        plan.groups
            .values()
            .filter(|summary| summary.units.0 > 0)
            .for_each(|summary| {
                let wanted = u32::from(summary.wanted.0);
                assert_eq!(wanted, summary.units.0.min(limit));
            });
    });
}
