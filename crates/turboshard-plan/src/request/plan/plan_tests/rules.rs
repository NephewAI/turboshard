//! Property tests for the rules: shared host needs and task weights.

use bolero::check;
use bolero_generator::TypeGenerator;
use std::time::Duration;

use super::*;
use crate::rules::batch::{BatchDefinition, BatchRules};
use crate::tasks::weight::{RuleIndex, WeightSource};

/// A built-in host capability that a task may need.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
enum RuleHost {
    /// The Linux host.
    Linux,
    /// The macOS host.
    Macos,
}

impl From<RuleHost> for TaskTag {
    /// Returns the tag that needs this host.
    fn from(host: RuleHost) -> Self {
        let name = match host {
            RuleHost::Linux => "linux",
            RuleHost::Macos => "macos",
        };
        TaskTag::Needs(CapName::from(name))
    }
}

#[test]
fn tasks_sharing_a_heavy_prerequisite_share_a_unit_only_when_hosts_match() {
    check!()
        .with_type::<(Option<RuleHost>, Option<RuleHost>)>()
        .exhaustive()
        .for_each(|(first, second)| {
            let base = PlanRequest::sharing_a_prerequisite(
                Duration::from_secs(60),
                Duration::from_secs(10),
            );
            let pool = RunnerPool {
                has: vec![CapName::from("linux"), CapName::from("macos")],
                ..RunnerPool::plain_pool()
            };
            let mut hosts = [*first, *second].into_iter().chain([None]);
            let tasks = base.tasks.clone().map_tasks(|_, task| {
                let host = hosts.next().flatten();
                let tags = host.map(TaskTag::from).into_iter().collect();
                TurboTask { tags, ..task }
            });
            let request = PlanRequest {
                tasks,
                pools: vec![pool],
                ..base
            };
            let Ok(plan) = request.plan_shards() else {
                return;
            };
            let together = plan.units.iter().any(|unit| unit.tasks.len() == 2);
            assert_eq!(together, first == second);
        });
}

/// Plans the request with tasks that never run in batches.
fn solve_unbatched(request: &PlanRequest) -> Option<(PlanRequest, ShardPlan)> {
    let batch = BatchRules::default();
    PlanRequest {
        batch,
        ..request.clone()
    }
    .solve_repaired()
}

#[test]
fn a_task_that_runs_in_batches_weighs_its_share_of_one() {
    check!()
        .with_type::<(PlanRequest, BatchDefinition)>()
        .for_each(|(request, definition)| {
            let Some((request, alone)) = solve_unbatched(request) else {
                return;
            };
            let Some(name) = alone.tasks.first().map(|task| &task.id.task)
            else {
                return;
            };
            let rules = [(name.clone(), definition.clone())];
            let batched = PlanRequest {
                batch: BatchRules(rules.into()),
                ..request
            };
            let batched = batched.plan_shards().unwrap();
            let members = u32::from(u16::from(definition.max_members));
            for (task, whole) in batched.tasks.iter().zip(&alone.tasks) {
                assert_eq!(task.id, whole.id);
                assert_eq!(task.weight.source, whole.weight.source);
                let share = if task.id.task == *name { members } else { 1 };
                let part = task.weight.duration.saturating_mul(share);
                let whole = whole.weight.duration;
                let rounding = Duration::from_millis(1).saturating_mul(share);
                assert!(part.abs_diff(whole) <= rounding);
            }
        });
}

#[test]
fn a_recorded_duration_beats_any_fallback() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let Some((request, plan)) = solve_unbatched(request) else {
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
            let pools = &request.pools;
            assert_eq!(weight.duration, recorded.normalize_for(pools));
        });
    });
}

/// Lists the reference-runner durations recorded for tasks of this name.
fn list_recorded_times(
    request: &PlanRequest,
    name: &TaskName,
) -> Vec<Duration> {
    let same = request
        .tasks
        .iter()
        .map(|(id, _)| id)
        .filter(|id| id.task == *name);
    let same = same.filter_map(|id| request.durations.get(id));
    same.map(|recorded| recorded.normalize_for(&request.pools))
        .collect()
}

#[test]
fn a_task_named_like_a_recorded_one_takes_the_rounded_mean() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let Some((request, plan)) = solve_unbatched(request) else {
            return;
        };
        let unrecorded = plan
            .tasks
            .iter()
            .filter(|task| !request.durations.contains_key(&task.id));
        unrecorded.for_each(|task| {
            let same = list_recorded_times(&request, &task.id.task);
            let count = u128::try_from(same.len()).unwrap_or(u128::MAX);
            let total = same.iter().sum::<Duration>().as_millis();
            let mean = total.saturating_add(count / 2).checked_div(count);
            let source = WeightSource::NameMean {
                task: task.id.task.clone(),
            };
            assert_eq!(mean.is_some(), task.weight.source == source);
            let weighed = task.weight.duration.as_millis();
            assert!(mean.is_none_or(|mean| mean == weighed));
        });
    });
}

#[test]
fn the_first_matching_fallback_wins_then_the_default() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let Some((request, plan)) = solve_unbatched(request) else {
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
            Some((&task.id, request.tasks.find_task(&task.id)?, &task.weight))
        });
        rest.for_each(|(id, task, weight)| {
            let rules = weights.fallback.iter().enumerate();
            let mut first = rules.filter(|(_, r)| r.matches_task(id, task));
            let wanted = first.next().map_or_else(
                || (WeightSource::Default, weights.default_seconds),
                |(at, matched)| {
                    let rule = RuleIndex(u16::try_from(at).unwrap_or(u16::MAX));
                    let source = WeightSource::Fallback { rule };
                    (source, matched.seconds)
                },
            );
            assert_eq!((weight.source.clone(), weight.duration), wanted);
        });
    });
}
