//! Properties of what a shard holds.

use std::collections::BTreeSet;

use bolero::check;

use super::*;

#[test]
fn every_planned_task_lands_on_exactly_one_runner() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let Some((_, plan)) = request.solved() else {
            return;
        };
        let placed = plan.placed();
        let unique: BTreeSet<&TaskKey> = placed.iter().copied().collect();
        assert_eq!(unique.len(), placed.len(), "a task placed twice");
        assert_eq!(unique, plan.kept());
    });
}

#[test]
fn a_fixed_fleet_never_gets_more_than_it_has_free() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let Some((request, plan)) = request.solved() else {
            return;
        };
        for (at, pool) in request.pools.iter().enumerate() {
            let placed = plan.shards.iter().filter(|s| s.pool.0 == at).count();
            let free = request.free.get(&pool.name).map_or(0, |free| free.0);
            let queued = plan.queues_on(&pool.name);
            assert!(
                pool.fleet == Fleet::Unlimited
                    || placed <= usize::from(free)
                    || queued
            );
        }
    });
}

#[test]
fn shards_set_up_only_what_their_tasks_need() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let Some((request, plan)) = request.solved() else {
            return;
        };
        let is_setup = |name: &&CapName| {
            matches!(
                request.capabilities.kind(name),
                Some(CapabilityKind::Setup(_))
            )
        };
        for shard in &plan.shards {
            let tasks = plan.tasks_of(shard);
            let needs = tasks.flat_map(|task| task.needs.iter());
            let needed: BTreeSet<CapName> =
                needs.filter(is_setup).cloned().collect();
            assert_eq!(shard.setup, needed);
            for (name, flag) in &shard.entry.needs {
                assert_eq!(*flag == Flag::On, needed.contains(name));
            }
        }
    });
}

#[test]
fn an_entry_carries_its_pools_profile() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let Some((request, plan)) = request.solved() else {
            return;
        };
        for shard in &plan.shards {
            let Some(pool) = request.pool_of(shard) else {
                return;
            };
            let entry = &shard.entry;
            assert_eq!(entry.pool, pool.name);
            assert_eq!(entry.cpus, pool.shard.cpus);
            assert_eq!(entry.ram, pool.shard.ram());
            assert_eq!(entry.concurrency, pool.shard.concurrency);
            assert_eq!(entry.workers, pool.shard.workers());
            let has: BTreeSet<&CapName> = entry.has.keys().collect();
            assert_eq!(has, pool.has.iter().collect::<BTreeSet<_>>());
        }
    });
}

#[test]
fn an_entry_lists_its_tasks_shortest_first_within_its_seconds() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let Some((_, plan)) = request.solved() else {
            return;
        };
        for shard in &plan.shards {
            let tasks = shard.entry.tasks.values();
            let seconds: Vec<u32> = tasks.map(|task| task.seconds.0).collect();
            let sum = seconds
                .iter()
                .fold(0u32, |sum, each| sum.saturating_add(*each));
            assert!(seconds.windows(2).all(|pair| pair.first() <= pair.get(1)));
            assert!(shard.entry.seconds.0 <= sum);
            assert!(seconds.iter().all(|each| *each <= shard.entry.seconds.0));
        }
    });
}
