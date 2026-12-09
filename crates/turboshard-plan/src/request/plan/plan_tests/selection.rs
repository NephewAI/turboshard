//! Property tests for which tasks the plan keeps or drops.

use bolero::check;
use std::collections::BTreeSet;

use super::*;

#[test]
fn a_cache_false_task_follows_the_uncacheable_rule() {
    check!()
        .with_type::<(PlanRequest, UncacheableRule)>()
        .for_each(|(request, rule)| {
            let request = request.with_selection(SelectRun::Misses, *rule);
            let Some((request, plan)) = request.solve_repaired() else {
                return;
            };
            let kept = plan.kept_ids();
            let uncached =
                |task: &&TurboTask| task.cacheable == CachePolicy::Uncached;
            let uncacheable =
                request.planned_ids().into_iter().filter_map(|id| {
                    let task = request.tasks.find_task(&id).filter(uncached)?;
                    Some((id, task))
                });
            uncacheable.for_each(|(id, task)| {
                let affected = task.scope == AffectedScope::Affected;
                let want = match rule {
                    UncacheableRule::Always => true,
                    UncacheableRule::Affected => affected,
                    UncacheableRule::Never => false,
                };
                assert_eq!(kept.contains(&id), want);
            });
        });
}

#[test]
fn every_planned_task_is_listed_or_reached_and_has_a_script() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let Some((request, plan)) = request.solve_repaired() else {
            return;
        };
        let reachable = request.planned_ids();
        plan.tasks.iter().for_each(|task| {
            let script =
                request.tasks.find_task(&task.id).map(|task| task.script);
            assert!(reachable.contains(&task.id));
            assert_eq!(script, Some(ScriptPresence::Present));
        });
    });
}

#[test]
fn a_forced_run_plans_every_task_planning_reaches() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let request = PlanRequest {
            force: CacheForce::On,
            defer_to: None,
            ..request.clone()
        };
        let Some((request, plan)) = request.solve_repaired() else {
            return;
        };
        let planned: BTreeSet<TaskKey> =
            plan.kept_ids().into_iter().cloned().collect();
        assert_eq!(planned, request.planned_ids());
    });
}

#[test]
fn misses_keeps_what_the_cache_lacks_and_a_null_hash_is_a_miss() {
    check!()
        .with_type::<(PlanRequest, Vec<CacheState>)>()
        .for_each(|(request, answers)| {
            let request = request
                .with_selection(SelectRun::Misses, UncacheableRule::Always)
                .with_cache_answers(answers)
                .into_plannable();
            let Some((request, plan)) = request.solve_repaired() else {
                return;
            };
            let kept = plan.kept_ids();
            request.planned_ids().iter().for_each(|id| {
                assert_eq!(kept.contains(id), request.is_missed(id));
            });
        });
}

#[test]
fn affected_keeps_the_file_based_scope() {
    check!().with_type::<PlanRequest>().for_each(|request| {
        let request = request
            .with_selection(SelectRun::Affected, UncacheableRule::Affected);
        let Some((request, plan)) = request.solve_repaired() else {
            return;
        };
        let kept = plan.kept_ids();
        request.planned_ids().into_iter().for_each(|id| {
            let scope = request.tasks.find_task(&id).map(|task| task.scope);
            assert_eq!(
                kept.contains(&id),
                scope == Some(AffectedScope::Affected)
            );
        });
    });
}
