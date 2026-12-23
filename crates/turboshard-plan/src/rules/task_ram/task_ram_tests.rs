//! Property tests for the memory each task needs.

use bolero::check;

use super::*;

#[test]
fn a_task_needs_what_its_id_says_then_its_name_then_the_default() {
    check!()
        .with_type::<(TaskRam, TaskKey, Option<RamNeed>, Option<RamNeed>)>()
        .for_each(|(ram, id, by_id, by_name)| {
            let mut ram = ram.clone();
            ram.tasks.remove(&RateKey::Id(id.clone()));
            ram.tasks.remove(&RateKey::Task(id.task.clone()));
            let expected = by_id.or(*by_name).unwrap_or(ram.default);
            if let Some(need) = by_name {
                ram.tasks.insert(RateKey::Task(id.task.clone()), *need);
            }
            if let Some(need) = by_id {
                ram.tasks.insert(RateKey::Id(id.clone()), *need);
            }
            assert_eq!(ram.find_need(id), expected);
        });
}

#[test]
fn needs_load_from_a_flat_map_that_takes_no_zero() {
    check!()
        .with_type::<(TaskRam, u8)>()
        .for_each(|(ram, raw)| {
            let mut written = serde_json::to_value(ram).unwrap();
            let read =
                serde_json::from_value::<TaskRam>(written.clone()).unwrap();
            assert_eq!(&read, ram);
            written["build"] = serde_json::json!(raw);
            let loaded = serde_json::from_value::<TaskRam>(written);
            assert_eq!(loaded.is_ok(), *raw > 0);
        });
}
