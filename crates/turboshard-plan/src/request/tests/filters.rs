//! Properties of the rules that drop tasks the run would keep.

use std::num::NonZeroUsize;

use bolero::check;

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
                    let task = request.find_task(&id).filter(uncached)?;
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
fn sample_keeps_every_nth_task_of_those_selected() {
    check!().with_type::<(PlanRequest, TaskSample)>().for_each(
        |(request, sample)| {
            let all = PlanRequest {
                sample: TaskSample::All,
                defer_to: None,
                ..request.clone()
            };
            let some = PlanRequest {
                sample: *sample,
                defer_to: None,
                ..request.clone()
            };
            let (Some((_, all)), Some((_, some))) =
                (all.solve_repaired(), some.solve_repaired())
            else {
                return;
            };
            let every = sample.step_size().get();
            let want: Vec<&TaskKey> = all
                .tasks
                .iter()
                .map(|task| &task.id)
                .step_by(every)
                .collect();
            let got: Vec<&TaskKey> =
                some.tasks.iter().map(|task| &task.id).collect();
            assert_eq!(got, want);
        },
    );
}

#[test]
fn a_sample_steps_by_its_every_and_all_steps_by_one() {
    check!().with_type::<NonZeroUsize>().for_each(|every| {
        assert_eq!(TaskSample::from(*every).step_size(), *every);
        assert_eq!(TaskSample::All.step_size(), NonZeroUsize::MIN);
    });
}
