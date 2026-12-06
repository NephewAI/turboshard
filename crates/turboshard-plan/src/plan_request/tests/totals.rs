//! Properties of the totals a plan reports.

use std::collections::BTreeSet;

use bolero::check;

use super::*;
use crate::duration::sum_saturating;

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
        let per_group = plan.runners_per_group();
        assert!(per_group.keys().all(|key| plan.groups.contains_key(key)));
        plan.groups.iter().for_each(|(group, summary)| {
            let own = plan.group_shards(group);
            let units: Vec<&ShardUnit> = own
                .iter()
                .flat_map(|shard| &shard.units)
                .filter_map(|at| plan.units.get(*at))
                .collect();
            let time = sum_saturating(units.iter().map(|u| u.duration));
            assert_eq!(summary.shards, RunnerCount::from(own.len()));
            let listed = per_group.get(group).copied().unwrap_or_default();
            assert_eq!(listed, summary.shards);
            assert_eq!(summary.units, ReportCount::from(units.len()));
            assert_eq!(
                u128::from(summary.planned_seconds.as_secs()),
                time.as_millis().div_ceil(1000)
            );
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
            let hits = request
                .planned_ids()
                .into_iter()
                .filter(|id| !request.is_missed(id));
            assert_eq!(
                plan.skipped.cache_hits,
                ReportCount::from(hits.count())
            );
            assert_eq!(plan.skipped.deferred, ReportCount(0));
        });
}

#[test]
fn a_shard_lists_what_it_waits_for() {
    check!()
        .with_type::<(PlanRequest, Vec<CacheState>)>()
        .for_each(|(request, answers)| {
            let request = request.with_cache_answers(answers).into_plannable();
            let Ok(plan) = request.plan_shards() else {
                return;
            };
            plan.shards.iter().for_each(|shard| {
                let listed: BTreeSet<&TaskKey> =
                    shard.entry.tasks.iter().map(|task| &task.id).collect();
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
                    let mut tasks = shard.entry.tasks.iter();
                    let listed = tasks.find(|each| each.id == task.id);
                    let hash = listed.and_then(|l| l.hash.clone());
                    assert_eq!(hash, task.hash);
                    let seconds =
                        task.weight.duration.as_millis().div_ceil(1000);
                    let listed =
                        listed.map(|l| u128::from(l.seconds.as_secs()));
                    assert_eq!(listed, Some(seconds));
                });
            });
        });
}
