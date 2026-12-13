//! Property tests for requests that can always be planned, and their matrices.

use std::time::Duration;

use bolero::check;

use super::*;
use crate::runners::capabilities::CapabilityKind;
use crate::shards::plan::MatrixBytes;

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
                assert_eq!(used.shards, RunnerCount::from(shards));
            });
    });
}

#[test]
fn every_shard_runs_the_before_tasks_setup_unless_its_pool_has_it() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let mut request = request.clone().into_plannable();
        let before = CapName::from("before-everything");
        let setup = CapabilityKind::Setup(Duration::from_secs(5));
        request.capabilities.defined.insert(before.clone(), setup);
        request.capabilities.before_tasks.insert(before.clone());
        let Ok(plan) = request.plan_shards() else {
            return;
        };
        plan.shards.iter().for_each(|shard| {
            let pool = &request.pools[shard.pool];
            let runs = CapFlag::from(!pool.has.contains(&before));
            assert_eq!(shard.entry.needs.get(&before), Some(&runs));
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
fn every_group_gets_a_matrix_of_its_shards_and_the_left_ones_of_the_rescue() {
    check!().with_type::<(PlanRequest, Vec<bool>)>().for_each(
        |(request, picks)| {
            let req = request.without_defer().into_plannable();
            let Ok(old) = req.plan_shards() else { return };
            let (next, _) = req.with_deferral(&old, picks);
            let Ok(plan) = next.plan_shards() else { return };
            let (Ok(matrices), Ok(left)) =
                (plan.bounded_matrices(), plan.left_matrices())
            else {
                return;
            };
            assert_eq!(matrices.len(), plan.groups.len());
            assert_eq!(left.len(), plan.groups.len());
            plan.groups.keys().for_each(|group| {
                let named = JobGroup(format!("left-{group}"));
                let rescue =
                    plan.left.iter().filter(|s| s.entry.group == *group);
                assert_eq!(
                    matrices.get(group).map(Vec::len),
                    Some(plan.group_shards(group).len())
                );
                assert_eq!(
                    left.get(&named).map(Vec::len),
                    Some(rescue.count())
                );
            });
        },
    );
}

#[test]
fn a_matrix_keeps_its_hashes_up_to_exactly_its_limit() {
    check!()
        .with_type::<(PlanRequest, Vec<CacheState>)>()
        .for_each(|(request, answers)| {
            let request = request.with_cache_answers(answers).into_plannable();
            let Ok(plan) = request.plan_shards() else {
                return;
            };
            let sized = plan.groups.keys().filter_map(|group| {
                let own = plan.group_shards(group);
                let entries: Vec<&MatrixEntry> =
                    own.iter().map(|shard| &shard.entry).collect();
                let size = serde_json::to_vec(&entries).ok()?.len();
                Some((group, own, size))
            });
            sized.for_each(|(group, own, size)| {
                let hashed = ShardPlan::lists_hashes(&own);
                let kept = |limit: usize| {
                    let matrices = plan.fit_within(MatrixBytes(limit));
                    let entries =
                        matrices.ok().and_then(|m| m.get(group).cloned());
                    let entries = entries.into_iter().flatten();
                    let mut tasks = entries.flat_map(|e| e.tasks);
                    tasks.any(|task| task.hash.is_some())
                };
                assert_eq!(kept(size), hashed);
                assert_eq!(kept(size.saturating_add(1)), hashed);
                assert!(!kept(size.saturating_sub(1)) || size == 0);
            });
        });
}

#[test]
fn the_same_request_plans_the_same_bytes() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let request = request.clone().into_repaired();
        let json = || {
            let plan = request.plan_shards().ok()?;
            serde_json::to_string(&plan).ok()
        };
        assert_eq!(json(), json());
    });
}

#[test]
fn every_group_gets_one_matrix_under_256_entries_numbered_from_one() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let Some((request, plan)) = request.solve_repaired() else {
            return;
        };
        let Ok(matrices) = plan.bounded_matrices() else {
            return;
        };
        let groups: Vec<&JobGroup> =
            request.pools.iter().map(|p| &p.group).collect();
        assert!(matrices.keys().all(|group| groups.contains(&group)));
        matrices.iter().for_each(|(group, entries)| {
            assert!(entries.len() < 256);
            entries.iter().enumerate().for_each(|(nth, entry)| {
                let (index, total) = (nth.saturating_add(1), entries.len());
                assert_eq!(usize::from(entry.index.0), index);
                let name = format!("{group} {index}/{total} · {}", entry.pool);
                assert_eq!(entry.name.0, name);
            });
        });
    });
}
