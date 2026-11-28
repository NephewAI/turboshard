//! Properties of the matrices a plan writes.

use bolero::check;

use super::*;

#[test]
fn the_same_request_plans_the_same_bytes() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let request = request.clone().into_repaired();
        let json =
            || request.plan_shards().and_then(|plan| plan.to_json()).ok();
        let first = json();
        assert_eq!(first, json());
        let parsed = first
            .map(|json| serde_json::from_str::<serde_json::Value>(&json.0));
        let version = parsed
            .map(|parsed| parsed.map(|json| json.get("version").cloned()));
        assert!(
            version.is_none_or(
                |version| version.is_ok_and(|v| v == Some(1.into()))
            )
        );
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

#[test]
fn a_matrix_over_its_limit_drops_its_hashes_and_one_under_it_keeps_them() {
    check!()
        .with_type::<(PlanRequest, u16)>()
        .for_each(|(request, limit)| {
            let Some((_, plan)) = request.solve_repaired() else {
                return;
            };
            let limit = MatrixBytes(usize::from(*limit));
            let Ok(matrices) = plan.matrices_within(limit) else {
                return;
            };
            matrices.iter().for_each(|(group, entries)| {
                let own = plan.group_shards(group);
                let size = |entries: &[&MatrixEntry]| {
                    serde_json::to_vec(entries).map_or(0, |b| b.len())
                };
                let full: Vec<&MatrixEntry> =
                    own.iter().map(|shard| &shard.entry).collect();
                let kept = entries.iter().any(|entry| {
                    entry.tasks.values().any(|t| t.hash.is_some())
                });
                assert_eq!(
                    kept,
                    ShardPlan::lists_hashes(&own) && size(&full) <= limit.0
                );
                assert!(
                    !kept
                        || size(&entries.iter().collect::<Vec<_>>()) <= limit.0
                );
            });
        });
}

#[test]
fn the_left_matrices_hold_the_rescue_shards_and_runners_on_counts_by_pool() {
    check!().with_type::<(PlanRequest, Vec<bool>)>().for_each(
        |(request, picks)| {
            let Some((base, before)) = request.without_defer().solve_repaired()
            else {
                return;
            };
            let (next, _) = base.with_deferral(&before, picks);
            let Ok(plan) = next.plan_shards() else {
                return;
            };
            let Ok(left) = plan.left_matrices() else {
                return;
            };
            left.iter().for_each(|(group, entries)| {
                let name = group.0.strip_prefix("left-").map(JobGroup::from);
                let own = name.iter().flat_map(|group| {
                    plan.left.iter().filter(move |s| s.entry.group == *group)
                });
                assert_eq!(entries.len(), own.count());
            });
            next.pools.iter().for_each(|pool| {
                let count = plan
                    .shards
                    .iter()
                    .filter(|shard| shard.entry.pool == pool.name)
                    .count();
                assert_eq!(usize::from(plan.runners_on(&pool.name).0), count);
            });
        },
    );
}
