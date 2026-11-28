//! Properties of weights.

mod describe;
mod support;

use std::collections::BTreeSet;

use bolero::check;

use super::*;
use crate::time::DurationSeconds;

type WeightInputs = (
    BTreeMap<TaskKey, TurboTask>,
    BTreeMap<TaskKey, RecordedDuration>,
    WeightRules,
);

#[test]
fn a_recorded_duration_beats_any_fallback() {
    check!().with_type::<WeightInputs>().for_each(
        |(tasks, durations, weights)| {
            let weigher = TaskWeigher::new(tasks, durations, weights);
            let recorded = tasks
                .iter()
                .filter_map(|(id, task)| Some((id, task, durations.get(id)?)));
            recorded.for_each(|(id, task, recorded)| {
                let weight = weigher.weigh_task(id, task);
                assert_eq!(weight.duration, recorded.duration);
                let source = WeightSource::Cache {
                    hash: recorded.hash.clone(),
                    run: recorded.run,
                };
                assert_eq!(weight.source, source);
            });
        },
    );
}

#[test]
fn without_a_recording_the_mean_for_the_task_name_comes_next() {
    check!().with_type::<WeightInputs>().for_each(
        |(tasks, durations, weights)| {
            let weigher = TaskWeigher::new(tasks, durations, weights);
            for (id, task) in
                tasks.iter().filter(|(id, _)| !durations.contains_key(*id))
            {
                let same: Vec<u64> = tasks
                    .keys()
                    .filter(|other| other.task == id.task)
                    .filter_map(|other| durations.get(other))
                    .map(|recorded| recorded.duration.0)
                    .collect();
                let weight = weigher.weigh_task(id, task);
                let count = u64::try_from(same.len()).unwrap_or(u64::MAX);
                let total: u64 = same.iter().sum();
                let rounded =
                    total.saturating_add(count.checked_div(2).unwrap_or(0));
                if let Some(mean) = rounded.checked_div(count) {
                    assert_eq!(weight.duration.0, mean);
                    assert_eq!(
                        weight.source,
                        WeightSource::NameMean {
                            task: id.task.clone()
                        }
                    );
                }
            }
        },
    );
}

#[test]
fn the_first_matching_fallback_wins_then_the_default() {
    check!().with_type::<WeightInputs>().for_each(
        |(tasks, durations, weights)| {
            let weigher = TaskWeigher::new(tasks, durations, weights);
            let recorded: BTreeSet<&TaskName> = durations
                .keys()
                .filter(|id| tasks.contains_key(*id))
                .map(|id| &id.task)
                .collect();
            for (id, task) in
                tasks.iter().filter(|(id, _)| !recorded.contains(&id.task))
            {
                assert_eq!(
                    weigher.weigh_task(id, task),
                    weights.expected_weight(id, task)
                );
            }
        },
    );
}

#[test]
fn a_weight_writes_whole_seconds_rounded_up_and_its_source() {
    check!().with_type::<WeightInputs>().for_each(
        |(tasks, durations, weights)| {
            let weigher = TaskWeigher::new(tasks, durations, weights);
            let each =
                tasks.iter().map(|(id, task)| weigher.weigh_task(id, task));
            each.for_each(|weight| {
                let json = serde_json::to_value(&weight).unwrap_or_default();
                let seconds =
                    u64::from(DurationSeconds::from(weight.duration).0);
                assert_eq!(
                    json.get("seconds").and_then(serde_json::Value::as_u64),
                    Some(seconds)
                );
                assert!(
                    json.get("source")
                        .is_some_and(serde_json::Value::is_string)
                );
            });
        },
    );
}
