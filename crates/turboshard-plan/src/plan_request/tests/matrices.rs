//! Properties of the matrices a plan writes.

use bolero::check;

use super::*;

#[test]
fn the_same_request_plans_the_same_bytes() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let request = request.clone().into_repaired();
        let json = || {
            request
                .plan_shards()
                .and_then(|plan| PlanJson::try_from(&plan))
                .ok()
        };
        let first = json();
        assert_eq!(first, json());
        let parsed = first
            .map(|json| serde_json::from_str::<serde_json::Value>(&json.0));
        let version = parsed
            .map(|parsed| parsed.map(|json| json.get("version").cloned()));
        assert!(
            version.is_none_or(
                |version| version.is_ok_and(|v| v == Some(2.into()))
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
