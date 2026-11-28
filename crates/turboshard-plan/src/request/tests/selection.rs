//! Properties of which tasks the plan keeps.

use std::collections::BTreeSet;

use bolero::check;

use super::*;

#[test]
fn every_planned_task_is_listed_or_reached_and_has_a_script() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let Some((request, plan)) = request.solved() else {
            return;
        };
        let reachable = request.planned_ids();
        plan.tasks.iter().for_each(|task| {
            let script = request.task(&task.id).map(|task| task.script);
            assert!(reachable.contains(&task.id));
            assert_eq!(script, Some(Script::Present));
        });
    });
}

#[test]
fn a_forced_run_plans_every_task_planning_reaches() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let request = PlanRequest {
            force: Force::On,
            sample: Sample::All,
            defer_to: None,
            ..request.clone()
        };
        let Some((request, plan)) = request.solved() else {
            return;
        };
        let planned: BTreeSet<TaskKey> =
            plan.kept().into_iter().cloned().collect();
        assert_eq!(planned, request.planned_ids());
    });
}

#[test]
fn misses_keeps_what_the_cache_lacks_and_a_null_hash_is_a_miss() {
    check!()
        .with_type::<(PlanRequest, Vec<CacheState>)>()
        .for_each(|(request, answers)| {
            let request = request
                .selecting(SelectRun::Misses, Uncacheable::Always)
                .answered(answers)
                .plannable();
            let Some((request, plan)) = request.solved() else {
                return;
            };
            let kept = plan.kept();
            let tasks = request.planned_ids().into_iter().filter_map(|id| {
                let task = request.task(&id)?;
                Some((id, task))
            });
            tasks.for_each(|(id, task)| {
                let answer =
                    task.hash.as_ref().and_then(|hash| request.cache.get(hash));
                let hit = task.cacheable == Cacheable::Cached
                    && answer == Some(&CacheState::Hit);
                assert_eq!(kept.contains(&id), !hit);
            });
        });
}

#[test]
fn affected_keeps_the_file_based_scope() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let request =
            request.selecting(SelectRun::Affected, Uncacheable::Affected);
        let Some((request, plan)) = request.solved() else {
            return;
        };
        let kept = plan.kept();
        request.planned_ids().into_iter().for_each(|id| {
            let scope = request.task(&id).map(|task| task.scope);
            assert_eq!(kept.contains(&id), scope == Some(Scope::Affected));
        });
    });
}
