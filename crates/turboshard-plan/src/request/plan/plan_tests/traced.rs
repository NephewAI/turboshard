//! Property tests for the tasks that a recorded trace vouches for.

use bolero::check;
use std::collections::BTreeSet;

use super::*;

/// Matches the planned tasks that `mask` picks, in the given mode.
fn with_matches(
    request: &PlanRequest,
    mask: &[bool],
    mode: TraceSkip,
) -> PlanRequest {
    let planned = request.planned_ids().into_iter();
    let matched = planned
        .zip(mask.iter().cycle())
        .filter(|(_, picked)| **picked)
        .map(|(id, _)| id)
        .collect();
    PlanRequest {
        traces: TraceMatches { mode, matched },
        defer_to: None,
        ..request.clone()
    }
}

/// Lists the tasks that wait on `id` through the scripted tasks or the groups
/// between them.
fn find_dependents(request: &PlanRequest, id: &TaskKey) -> BTreeSet<TaskKey> {
    let mut found = BTreeSet::new();
    let mut stack = vec![id.clone()];
    while let Some(at) = stack.pop() {
        for (other, task) in request.tasks.iter() {
            if request.dependency_ids(task).contains(&&at) {
                let fresh = found.insert(other.clone());
                if fresh && !request.is_scripted(other) {
                    stack.push(other.clone());
                }
            }
        }
    }
    found
}

#[test]
fn nothing_is_traced_when_skipping_is_off() {
    check!()
        .with_type::<(PlanRequest, Vec<bool>)>()
        .for_each(|(request, mask)| {
            let request = with_matches(request, mask, TraceSkip::Off);
            let Some((_, plan)) = request.solve_repaired() else {
                return;
            };
            assert!(plan.traced.is_empty());
            assert_eq!(plan.skipped.traced, ReportCount(0));
        });
}

#[test]
fn shadow_plans_what_off_plans_and_reports_what_on_would_skip() {
    check!()
        .with_type::<(PlanRequest, Vec<bool>)>()
        .for_each(|(request, mask)| {
            let off = with_matches(request, mask, TraceSkip::Off);
            let shadow = with_matches(request, mask, TraceSkip::Shadow);
            let on = with_matches(request, mask, TraceSkip::On);
            let (Some((_, off)), Some((_, shadow)), Some((_, on))) = (
                off.solve_repaired(),
                shadow.solve_repaired(),
                on.solve_repaired(),
            ) else {
                return;
            };
            assert_eq!(shadow.tasks, off.tasks);
            assert_eq!(shadow.shards, off.shards);
            assert_eq!(shadow.traced, on.traced);
            assert_eq!(shadow.skipped.traced, ReportCount(0));
        });
}

#[test]
fn an_enforced_skip_leaves_out_exactly_the_traced_tasks() {
    check!()
        .with_type::<(PlanRequest, Vec<bool>)>()
        .for_each(|(request, mask)| {
            let off = with_matches(request, mask, TraceSkip::Off);
            let on = with_matches(request, mask, TraceSkip::On);
            let (Some((_, off)), Some((_, on))) =
                (off.solve_repaired(), on.solve_repaired())
            else {
                return;
            };
            let traced: BTreeSet<&TaskKey> =
                on.traced.iter().map(|task| &task.id).collect();
            let before = off.kept_ids();
            let after = on.kept_ids();
            assert!(traced.iter().all(|id| before.contains(id)));
            assert!(traced.iter().all(|id| !after.contains(id)));
            let rest: BTreeSet<&TaskKey> =
                before.difference(&traced).copied().collect();
            assert_eq!(rest, after);
            assert_eq!(on.skipped.traced.0 as usize, traced.len());
        });
}

#[test]
fn a_traced_task_has_no_dependent_that_still_runs() {
    check!()
        .with_type::<(PlanRequest, Vec<bool>)>()
        .for_each(|(request, mask)| {
            let on = with_matches(request, mask, TraceSkip::On);
            let Some((request, plan)) = on.solve_repaired() else {
                return;
            };
            let running = plan.kept_ids();
            plan.traced.iter().for_each(|traced| {
                let blocked = find_dependents(&request, &traced.id)
                    .iter()
                    .any(|other| running.contains(other));
                assert!(!blocked, "{} still has a running dependent", traced.id);
            });
        });
}

#[test]
fn only_matched_tasks_that_missed_the_cache_are_traced() {
    check!()
        .with_type::<(PlanRequest, Vec<bool>)>()
        .for_each(|(request, mask)| {
            let on = with_matches(request, mask, TraceSkip::On);
            let Some((request, plan)) = on.solve_repaired() else {
                return;
            };
            plan.traced.iter().for_each(|traced| {
                assert!(request.traces.matched.contains(&traced.id));
                assert!(request.is_missed(&traced.id));
            });
        });
}
