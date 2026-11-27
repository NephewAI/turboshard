//! Properties of weights.

use std::collections::BTreeSet;

use bolero::check;

use super::*;

impl Weights {
    /// The weight the first matching rule gives, else the default.
    fn expected(&self, id: &TaskKey, task: &Task) -> Weight {
        let rules = self.fallback.iter().enumerate();
        let first = rules.into_iter().find(|(_, rule)| rule.matches(id, task));
        if let Some((at, rule)) = first {
            let at = u16::try_from(at).unwrap_or(u16::MAX);
            let source = WeightSource::Fallback {
                rule: RuleIndex(at),
            };
            return Weight {
                duration: rule.seconds.into(),
                source,
            };
        }
        let duration = self.default_seconds.into();
        Weight {
            duration,
            source: WeightSource::Default,
        }
    }
}

type Inputs = (
    BTreeMap<TaskKey, Task>,
    BTreeMap<TaskKey, Recorded>,
    Weights,
);

#[test]
fn a_recorded_duration_beats_any_fallback() {
    check!()
        .with_type::<Inputs>()
        .for_each(|(tasks, durations, weights)| {
            let weigher = Weigher::new(tasks, durations, weights);
            for (id, task) in tasks {
                let Some(recorded) = durations.get(id) else {
                    continue;
                };
                let weight = weigher.weigh(id, task);
                assert_eq!(weight.duration, recorded.duration);
                let source = WeightSource::Cache {
                    hash: recorded.hash.clone(),
                    run: recorded.run,
                };
                assert_eq!(weight.source, source);
            }
        });
}

#[test]
fn without_a_recording_the_mean_for_the_task_name_comes_next() {
    check!()
        .with_type::<Inputs>()
        .for_each(|(tasks, durations, weights)| {
            let weigher = Weigher::new(tasks, durations, weights);
            for (id, task) in
                tasks.iter().filter(|(id, _)| !durations.contains_key(*id))
            {
                let same: Vec<u64> = tasks
                    .keys()
                    .filter(|other| other.task == id.task)
                    .filter_map(|other| durations.get(other))
                    .map(|recorded| recorded.duration.0)
                    .collect();
                let weight = weigher.weigh(id, task);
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
        });
}

#[test]
fn the_first_matching_fallback_wins_then_the_default() {
    check!()
        .with_type::<Inputs>()
        .for_each(|(tasks, durations, weights)| {
            let weigher = Weigher::new(tasks, durations, weights);
            let recorded: BTreeSet<&TaskName> = durations
                .keys()
                .filter(|id| tasks.contains_key(*id))
                .map(|id| &id.task)
                .collect();
            for (id, task) in
                tasks.iter().filter(|(id, _)| !recorded.contains(&id.task))
            {
                assert_eq!(weigher.weigh(id, task), weights.expected(id, task));
            }
        });
}

#[test]
fn a_weight_writes_whole_seconds_rounded_up_and_its_source() {
    check!()
        .with_type::<Inputs>()
        .for_each(|(tasks, durations, weights)| {
            let weigher = Weigher::new(tasks, durations, weights);
            for (id, task) in tasks {
                let weight = weigher.weigh(id, task);
                let json = serde_json::to_value(&weight).unwrap_or_default();
                let seconds = u64::from(Seconds::from(weight.duration).0);
                assert_eq!(
                    json.get("seconds").and_then(serde_json::Value::as_u64),
                    Some(seconds)
                );
                assert!(
                    json.get("source")
                        .is_some_and(serde_json::Value::is_string)
                );
            }
        });
}
