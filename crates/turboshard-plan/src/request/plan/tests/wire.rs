//! Property tests for a shard entry as plan.json and the shard job read it.

use bolero::check;

use super::*;
use crate::shards::matrix::MatrixEntry;

#[test]
fn an_entry_reads_back_with_each_task_under_its_own_id() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let Some((_, plan)) = request.solve_repaired() else {
            return;
        };
        plan.shards.iter().for_each(|shard| {
            let json = serde_json::to_value(&shard.entry).ok();
            let listed: Vec<String> = json
                .as_ref()
                .and_then(|json| json.get("tasks"))
                .and_then(serde_json::Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(|task| task.get("id")?.as_str())
                .map(String::from)
                .collect();
            let expected: Vec<String> = shard
                .entry
                .tasks
                .iter()
                .map(|task| task.id.to_string())
                .collect();
            assert_eq!(listed, expected);
            let back = json.and_then(|json| {
                serde_json::from_value::<MatrixEntry>(json).ok()
            });
            assert_eq!(back.as_ref(), Some(&shard.entry));
        });
    });
}
