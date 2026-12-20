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
        for (other, task) in &request.tasks {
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
    check!().with_type::<(PlanRequest, Vec<bool>)>().for_each(
        |(request, mask)| {
            let request = with_matches(request, mask, TraceSkip::Off);
            let Some((_, plan)) = request.solve_repaired() else {
                return;
            };
            assert!(plan.traced.is_empty());
            assert_eq!(plan.skipped.traced, ReportCount(0));
        },
    );
}

#[test]
fn shadow_plans_what_off_plans_and_reports_what_on_would_skip() {
    check!().with_type::<(PlanRequest, Vec<bool>)>().for_each(
        |(request, mask)| {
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
        },
    );
}

#[test]
fn an_enforced_skip_leaves_out_exactly_the_traced_tasks() {
    check!().with_type::<(PlanRequest, Vec<bool>)>().for_each(
        |(request, mask)| {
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
        },
    );
}

#[test]
fn a_traced_task_has_no_dependent_that_still_runs() {
    check!().with_type::<(PlanRequest, Vec<bool>)>().for_each(
        |(request, mask)| {
            let on = with_matches(request, mask, TraceSkip::On);
            let Some((request, plan)) = on.solve_repaired() else {
                return;
            };
            let running = plan.kept_ids();
            plan.traced.iter().for_each(|traced| {
                let blocked = find_dependents(&request, &traced.id)
                    .iter()
                    .any(|other| running.contains(other));
                assert!(
                    !blocked,
                    "{} still has a running dependent",
                    traced.id
                );
            });
        },
    );
}

#[test]
fn only_matched_tasks_that_missed_the_cache_are_traced() {
    check!().with_type::<(PlanRequest, Vec<bool>)>().for_each(
        |(request, mask)| {
            let on = with_matches(request, mask, TraceSkip::On);
            let Some((request, plan)) = on.solve_repaired() else {
                return;
            };
            plan.traced.iter().for_each(|traced| {
                assert!(request.traces.matched.contains(&traced.id));
                assert!(request.is_missed(&traced.id));
            });
        },
    );
}

/// The tasks the plan traced and the tasks it runs, by package name.
struct ChainPlan {
    /// The traced tasks.
    traced: Vec<String>,
    /// The tasks that run.
    running: Vec<String>,
}

/// Builds the key of the chain task `name`.
fn chain_key(name: &str) -> TaskKey {
    TaskKey {
        package: PackageName(name.to_owned()),
        task: TaskName::from("t"),
    }
}

/// Builds the chain `a <- b <- c`, where each task waits for the one before.
fn build_chain() -> TaskList {
    let task = |name: &str, deps: Vec<TaskIndex>| {
        let hash = TaskHash::from(format!("hash-{name}"));
        TurboTask {
            hash: Some(hash),
            ..TurboTask::plain_task(deps, ListingStatus::Listed)
        }
    };
    TaskList::new(vec![
        (chain_key("a"), task("a", vec![])),
        (chain_key("b"), task("b", vec![TaskIndex(0)])),
        (chain_key("c"), task("c", vec![TaskIndex(1)])),
    ])
    .unwrap()
}

/// Plans the chain with `hits` in the cache and `matched` vouched for by
/// traces.
fn plan_chain(hits: &[&str], matched: &[&str], mode: TraceSkip) -> ChainPlan {
    let cache = hits
        .iter()
        .map(|name| (TaskHash::from(format!("hash-{name}")), CacheState::Hit))
        .collect();
    let request = PlanRequest {
        tasks: build_chain(),
        cache,
        traces: TraceMatches {
            mode,
            matched: matched.iter().map(|name| chain_key(name)).collect(),
        },
        ..PlanRequest::from_nephew_pools(ReportCount(0), FreeRunners(1))
    };
    let plan = request.plan_shards().unwrap();
    let name = |id: &TaskKey| id.package.0.clone();
    ChainPlan {
        traced: plan.traced.iter().map(|task| name(&task.id)).collect(),
        running: plan.tasks.iter().map(|task| name(&task.id)).collect(),
    }
}

/// Works out by hand which tasks of the chain a trace may skip: from the end
/// of the chain, a matched task that missed goes when what waits on it is
/// gone, whether it hit the cache or was skipped itself.
fn skip_by_hand(hit: [bool; 3], matched: [bool; 3]) -> [bool; 3] {
    let mut skipped = [false; 3];
    let mut gone_after = true;
    for at in (0..3).rev() {
        skipped[at] = matched[at] && !hit[at] && gone_after;
        gone_after = hit[at] || skipped[at];
    }
    skipped
}

/// Lists the names of the chain tasks that `mask` picks.
fn pick_names(mask: [bool; 3]) -> Vec<&'static str> {
    ["a", "b", "c"]
        .into_iter()
        .zip(mask)
        .filter(|(_, on)| *on)
        .map(|(name, _)| name)
        .collect()
}

#[test]
fn a_task_is_skipped_only_when_everything_that_waits_on_it_is_too() {
    check!()
        .with_type::<([bool; 3], [bool; 3])>()
        .exhaustive()
        .for_each(|(hit, matched)| {
            let (hits, matches) = (pick_names(*hit), pick_names(*matched));
            let on = plan_chain(&hits, &matches, TraceSkip::On);
            let skipped = skip_by_hand(*hit, *matched);
            assert_eq!(on.traced, pick_names(skipped));
            let gone = [0, 1, 2].map(|at| hit[at] || skipped[at]);
            assert_eq!(on.running, pick_names(gone.map(|gone| !gone)));
            let shadow = plan_chain(&hits, &matches, TraceSkip::Shadow);
            assert_eq!(shadow.traced, on.traced);
            assert_eq!(shadow.running, pick_names(hit.map(|hit| !hit)));
        });
}
