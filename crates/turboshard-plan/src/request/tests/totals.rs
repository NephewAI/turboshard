//! Properties of the totals a plan reports.

use std::collections::BTreeSet;

use bolero::check;

use super::*;

#[test]
fn a_groups_totals_are_those_of_its_shards() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let request = request.clone().into_plannable();
        let Ok(plan) = request.plan_shards() else {
            return;
        };
        let groups: BTreeSet<&JobGroup> =
            request.pools.iter().map(|pool| &pool.group).collect();
        assert_eq!(plan.groups.keys().collect::<BTreeSet<_>>(), groups);
        plan.groups.iter().for_each(|(group, summary)| {
            let own = plan.group_shards(group);
            let units: Vec<&ShardUnit> = own
                .iter()
                .flat_map(|shard| &shard.units)
                .filter_map(|at| plan.units.get(at.0))
                .collect();
            let time: DurationMillis = units.iter().map(|u| u.duration).sum();
            assert_eq!(summary.shards, RunnerCount::from_shards(own.len()));
            assert_eq!(summary.units, ReportCount::from_total(units.len()));
            assert_eq!(
                u64::from(summary.planned_seconds.0),
                time.0.div_ceil(1000)
            );
            assert!(usize::from(summary.wanted.0) >= own.len());
        });
    });
}

#[test]
fn skipped_counts_the_planned_tasks_that_hit_the_cache() {
    check!()
        .with_type::<(PlanRequest, Vec<CacheState>)>()
        .for_each(|(request, answers)| {
            let request = request
                .with_selection(SelectRun::Misses, UncacheableRule::Always)
                .with_cache_answers(answers)
                .into_plannable();
            let Ok(plan) = request.plan_shards() else {
                return;
            };
            let hits = request.planned_ids().into_iter().filter(|id| {
                request.find_task(id).is_some_and(|task| {
                    task.cacheable == CachePolicy::Cached
                        && task
                            .hash
                            .as_ref()
                            .and_then(|hash| request.cache.get(hash))
                            == Some(&CacheState::Hit)
                })
            });
            assert_eq!(
                plan.skipped.cache_hits,
                ReportCount::from_total(hits.count())
            );
            assert_eq!(plan.skipped.deferred, ReportCount(0));
        });
}

#[test]
fn a_shard_lists_what_it_waits_for_and_flags_each_setup_it_needs() {
    check!()
        .with_type::<(PlanRequest, Vec<CacheState>)>()
        .for_each(|(request, answers)| {
            let request = request.with_cache_answers(answers).into_plannable();
            let Ok(plan) = request.plan_shards() else {
                return;
            };
            let setups = request.capabilities.setup_capabilities();
            let setups: BTreeSet<&CapName> = setups.map(|(n, _)| n).collect();
            plan.shards.iter().for_each(|shard| {
                let listed: BTreeSet<&TaskKey> =
                    shard.entry.tasks.keys().collect();
                let planned: BTreeSet<&TaskKey> =
                    shard.planned.iter().collect();
                assert!(planned.is_subset(&listed));
                let waited = |id: &&TaskKey| request.missed_scripts_of(id);
                let closed = listed.iter().flat_map(waited);
                assert!(closed.into_iter().all(|dep| listed.contains(dep)));
                let others = listed.difference(&planned);
                assert!(
                    others.into_iter().all(|id| request.is_missed_script(id))
                );
                let flagged = shard.entry.needs.keys().collect();
                assert_eq!(setups, flagged);
            });
        });
}

#[test]
fn an_entry_lists_the_hash_and_seconds_of_each_planned_task() {
    check!()
        .with_type::<(PlanRequest, Vec<CacheState>)>()
        .for_each(|(request, answers)| {
            let request = request.with_cache_answers(answers).into_plannable();
            let Ok(plan) = request.plan_shards() else {
                return;
            };
            plan.shards.iter().for_each(|shard| {
                plan.tasks_of(shard).for_each(|task| {
                    let listed = shard.entry.tasks.get(&task.id);
                    assert_eq!(listed.and_then(|l| l.hash.clone()), task.hash);
                    let seconds = DurationSeconds::from(task.weight.duration);
                    assert_eq!(listed.map(|l| l.seconds), Some(seconds));
                });
            });
        });
}
