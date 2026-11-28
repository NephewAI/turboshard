//! Properties of the matrices of plans that can always be planned.

use bolero::check;

use super::*;

#[test]
fn every_group_gets_a_matrix_of_its_shards_and_the_left_ones_of_the_rescue() {
    check!().with_type::<(PlanRequest, Vec<bool>)>().for_each(
        |(request, picks)| {
            let request = request.standalone().plannable();
            let Ok(before) = request.plan() else { return };
            let (deferring, _) = request.deferring(&before, picks);
            let Ok(plan) = deferring.plan() else { return };
            let (Ok(matrices), Ok(left)) =
                (plan.matrices(), plan.left_matrices())
            else {
                return;
            };
            assert_eq!(matrices.len(), plan.groups.len());
            assert_eq!(left.len(), plan.groups.len());
            for group in plan.groups.keys() {
                let named = JobGroup(format!("left-{group}"));
                let rescue =
                    plan.left.iter().filter(|s| s.entry.group == *group);
                assert_eq!(
                    matrices.get(group).map(Vec::len),
                    Some(plan.group(group).len())
                );
                assert_eq!(
                    left.get(&named).map(Vec::len),
                    Some(rescue.count())
                );
            }
        },
    );
}

#[test]
fn a_matrix_keeps_its_hashes_up_to_exactly_its_limit() {
    check!()
        .with_type::<(PlanRequest, Vec<CacheState>)>()
        .for_each(|(request, answers)| {
            let request = request.answered(answers).plannable();
            let Ok(plan) = request.plan() else { return };
            for group in plan.groups.keys() {
                let own = plan.group(group);
                let entries: Vec<&MatrixEntry> =
                    own.iter().map(|shard| &shard.entry).collect();
                let Ok(size) = serde_json::to_vec(&entries).map(|b| b.len())
                else {
                    return;
                };
                let hashed = Plan::lists_hashes(&own);
                let kept = |limit: usize| {
                    let matrices = plan.matrices_within(MatrixBytes(limit));
                    let entries =
                        matrices.ok().and_then(|m| m.get(group).cloned());
                    entries.is_some_and(|entries| {
                        entries
                            .iter()
                            .any(|e| e.tasks.values().any(|t| t.hash.is_some()))
                    })
                };
                assert_eq!(kept(size), hashed);
                assert_eq!(kept(size.saturating_add(1)), hashed);
                assert!(!kept(size.saturating_sub(1)) || size == 0);
            }
        });
}
