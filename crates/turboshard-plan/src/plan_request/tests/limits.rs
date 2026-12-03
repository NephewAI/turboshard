//! Properties of the matrices of plans that can always be planned.

use bolero::check;

use super::*;
use crate::names::JobGroup;
use crate::shard_plan::MatrixBytes;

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
                    let matrices = plan.fit_matrices(
                        &plan.shards,
                        MatrixBytes(limit),
                        JobGroup::clone,
                    );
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
