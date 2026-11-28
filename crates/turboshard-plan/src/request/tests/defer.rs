//! Properties of deferring to another run.

use std::collections::BTreeSet;

use bolero::check;

use super::*;

#[test]
fn deferred_tasks_are_covered_by_the_other_run_and_rescued() {
    check!().with_type::<(PlanRequest, Vec<bool>)>().for_each(
        |(request, picks)| {
            let Some((plain, before)) =
                request.standalone().plannable().solved()
            else {
                return;
            };
            let (deferring, runs) = plain.deferring(&before, picks);
            let Ok(after) = deferring.plan() else {
                return;
            };
            let left: BTreeSet<&TaskKey> = after.deferred.iter().collect();
            let both: BTreeSet<&TaskKey> =
                after.kept().union(&left).copied().collect();
            assert!(after.kept().is_disjoint(&left));
            assert_eq!(both, before.kept());
            assert_eq!(after.rescued(), left);
            assert_eq!(
                usize::try_from(after.skipped.deferred.0).ok(),
                Some(left.len())
            );
            for id in &left {
                let hash = plain.task(id).and_then(|task| task.hash.as_ref());
                assert_eq!(runs.get(*id), hash);
            }
        },
    );
}

#[test]
fn nothing_a_remaining_task_depends_on_is_left_out() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let plain = PlanRequest {
            defer_to: None,
            force: Force::On,
            ..request.clone()
        };
        let Some((plain, before)) = plain.plannable().solved() else {
            return;
        };
        let runs = before
            .tasks
            .iter()
            .filter_map(|t| Some((t.id.clone(), t.hash.clone()?)));
        let deferring = PlanRequest {
            defer_to: Some(OtherPlan {
                runs: runs.collect(),
            }),
            ..plain
        };
        let Ok(after) = deferring.plan() else { return };
        for id in after.kept() {
            let deps =
                deferring.task(id).into_iter().flat_map(|task| &task.deps);
            assert!(deps.into_iter().all(|dep| !after.deferred.contains(dep)));
        }
    });
}

#[test]
fn a_task_the_other_run_runs_and_nothing_needs_is_left_out() {
    check!().with_type::<(PlanRequest, Vec<bool>)>().for_each(
        |(request, picks)| {
            let Some((plain, before)) =
                request.standalone().plannable().solved()
            else {
                return;
            };
            let (deferring, runs) = plain.deferring(&before, picks);
            let Ok(after) = deferring.plan() else {
                return;
            };
            let tasks = deferring.tasks.values();
            let needed: BTreeSet<&TaskKey> =
                tasks.flat_map(|task| &task.deps).collect();
            for id in runs.keys() {
                assert!(needed.contains(id) || after.deferred.contains(id));
            }
        },
    );
}
