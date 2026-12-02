//! Properties of the weights a plan gives its tasks.

use bolero::check;

use super::*;
use crate::task_weight::{RuleIndex, WeightSource};

#[test]
fn a_recorded_duration_beats_any_fallback() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let Some((request, plan)) = request.solve_repaired() else {
            return;
        };
        let recorded = plan.tasks.iter().filter_map(|task| {
            Some((request.durations.get(&task.id)?, &task.weight))
        });
        recorded.for_each(|(recorded, weight)| {
            let source = WeightSource::Cache {
                hash: recorded.hash.clone(),
                run: recorded.run,
            };
            assert_eq!(weight.source, source);
            assert_eq!(weight.duration, recorded.duration);
        });
    });
}

#[test]
fn a_task_named_like_a_recorded_one_takes_the_rounded_mean() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let Some((request, plan)) = request.solve_repaired() else {
            return;
        };
        let times = |name: &TaskName| -> Vec<u64> {
            let same = request
                .tasks
                .iter()
                .map(|(id, _)| id)
                .filter(|id| id.task == *name);
            let same = same.filter_map(|id| request.durations.get(id));
            same.map(|recorded| recorded.duration.0).collect()
        };
        let unrecorded = plan
            .tasks
            .iter()
            .filter(|task| !request.durations.contains_key(&task.id));
        unrecorded.for_each(|task| {
            let same = times(&task.id.task);
            let count = u64::try_from(same.len()).unwrap_or(u64::MAX);
            let total: u64 = same.iter().sum();
            let rounded = total.saturating_add(count / 2);
            let mean = rounded.checked_div(count).map(DurationMillis);
            let source = WeightSource::NameMean {
                task: task.id.task.clone(),
            };
            assert_eq!(mean.is_some(), task.weight.source == source);
            assert!(mean.is_none_or(|mean| mean == task.weight.duration));
        });
    });
}

#[test]
fn the_first_matching_fallback_wins_then_the_default() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let Some((request, plan)) = request.solve_repaired() else {
            return;
        };
        let weights = &request.weights;
        let rest = plan.tasks.iter().filter(|task| {
            matches!(
                task.weight.source,
                WeightSource::Fallback { .. } | WeightSource::Default
            )
        });
        let rest = rest.filter_map(|task| {
            Some((&task.id, request.find_task(&task.id)?, &task.weight))
        });
        rest.for_each(|(id, task, weight)| {
            let rules = weights.fallback.iter().enumerate();
            let mut first = rules.filter(|(_, r)| r.matches_task(id, task));
            let wanted = first.next().map_or_else(
                || (WeightSource::Default, weights.default_seconds.into()),
                |(at, matched)| {
                    let rule = RuleIndex(u16::try_from(at).unwrap_or(u16::MAX));
                    let source = WeightSource::Fallback { rule };
                    (source, matched.seconds.into())
                },
            );
            assert_eq!((weight.source.clone(), weight.duration), wanted);
        });
    });
}
