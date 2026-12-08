//! Property tests for what a shard holds.

use std::collections::BTreeSet;

use bolero::check;

use super::*;

#[test]
fn every_planned_task_lands_on_exactly_one_runner() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let Some((_, plan)) = request.solve_repaired() else {
            return;
        };
        let placed = plan.placed_ids();
        let unique: BTreeSet<&TaskKey> = placed.iter().copied().collect();
        assert_eq!(unique.len(), placed.len(), "a task placed twice");
        assert_eq!(unique, plan.kept_ids());
    });
}

#[test]
fn a_fixed_fleet_never_gets_more_than_it_has_free() {
    check!().with_type::<(PlanRequest, FreeRunners)>().for_each(
        |(request, free)| {
            let Some((mut request, _)) = request.solve_repaired() else {
                return;
            };
            request.pools.iter_mut().for_each(|pool| {
                pool.fleet = FleetKind::Fixed;
                request.free.insert(pool.name.clone(), *free);
            });
            let Ok(plan) = request.plan_shards() else {
                return;
            };
            request.pools.iter().enumerate().for_each(|(at, pool)| {
                let placed =
                    plan.shards.iter().filter(|s| s.pool == at).count();
                let queued = plan.queues_on(&pool.name);
                assert!(placed <= usize::from(free.0) || queued);
            });
        },
    );
}

#[test]
fn shards_set_up_only_what_their_tasks_need() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let Some((request, plan)) = request.solve_repaired() else {
            return;
        };
        let setups: BTreeSet<&CapName> = request
            .capabilities
            .setup_capabilities()
            .map(|(name, _)| name)
            .collect();
        plan.shards.iter().for_each(|shard| {
            let has: BTreeSet<&CapName> = request
                .pool_of(shard)
                .map_or_else(BTreeSet::new, |pool| pool.has.iter().collect());
            let needed: BTreeSet<CapName> = plan
                .tasks_of(shard)
                .flat_map(|task| task.needs.iter())
                .filter(|cap| setups.contains(cap) && !has.contains(cap))
                .cloned()
                .collect();
            assert_eq!(shard.setup, needed);
            shard.entry.needs.iter().for_each(|(name, flag)| {
                assert_eq!(*flag == CapFlag::On, needed.contains(name));
            });
            let flagged: BTreeSet<&CapName> =
                shard.entry.needs.keys().collect();
            assert_eq!(setups, flagged);
        });
    });
}

#[test]
fn an_entry_carries_its_pools_profile() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let Some((request, plan)) = request.solve_repaired() else {
            return;
        };
        let shards = plan
            .shards
            .iter()
            .filter_map(|shard| Some((shard, request.pool_of(shard)?)));
        shards.for_each(|(shard, pool)| {
            let entry = &shard.entry;
            assert_eq!(entry.pool, pool.name);
            assert_eq!(entry.cpus, pool.shard.cpus);
            assert_eq!(entry.ram, pool.shard.runner_ram());
            assert_eq!(entry.concurrency, pool.shard.concurrency);
            assert_eq!(entry.workers, pool.shard.task_workers());
            let has: BTreeSet<&CapName> = entry.has.keys().collect();
            assert_eq!(has, pool.has.iter().collect::<BTreeSet<_>>());
        });
    });
}

#[test]
fn an_entry_lists_its_tasks_shortest_first_within_its_seconds() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let Some((_, plan)) = request.solve_repaired() else {
            return;
        };
        plan.shards.iter().for_each(|shard| {
            let tasks = shard.entry.tasks.iter();
            let seconds: Vec<u64> =
                tasks.map(|task| task.seconds.as_secs()).collect();
            let sum = seconds
                .iter()
                .fold(0u64, |sum, each| sum.saturating_add(*each));
            assert!(seconds.windows(2).all(|pair| pair.first() <= pair.get(1)));
            assert!(shard.entry.seconds.as_secs() <= sum);
            assert!(
                seconds
                    .iter()
                    .all(|each| *each <= shard.entry.seconds.as_secs())
            );
        });
    });
}
