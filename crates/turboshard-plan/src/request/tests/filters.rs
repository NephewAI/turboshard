//! Properties of the rules that drop tasks the run would keep.

use std::num::NonZeroUsize;

use bolero::check;

use super::*;

#[test]
fn a_cache_false_task_follows_the_uncacheable_rule() {
    check!().with_type::<(PlanRequest, Uncacheable)>().for_each(
        |(request, rule)| {
            let request = request.selecting(SelectRun::Misses, *rule);
            let Some((request, plan)) = request.solved() else {
                return;
            };
            let kept = plan.kept();
            let uncached = |task: &&Task| task.cacheable == Cacheable::Uncached;
            let uncacheable =
                request.planned_ids().into_iter().filter_map(|id| {
                    let task = request.task(&id).filter(uncached)?;
                    Some((id, task))
                });
            uncacheable.for_each(|(id, task)| {
                let affected = task.scope == Scope::Affected;
                let want = match rule {
                    Uncacheable::Always => true,
                    Uncacheable::Affected => affected,
                    Uncacheable::Never => false,
                };
                assert_eq!(kept.contains(&id), want);
            });
        },
    );
}

#[test]
fn sample_keeps_every_nth_task_of_those_selected() {
    check!().with_type::<(PlanRequest, Sample)>().for_each(
        |(request, sample)| {
            let all = PlanRequest {
                sample: Sample::All,
                defer_to: None,
                ..request.clone()
            };
            let some = PlanRequest {
                sample: *sample,
                defer_to: None,
                ..request.clone()
            };
            let (Some((_, all)), Some((_, some))) =
                (all.solved(), some.solved())
            else {
                return;
            };
            let every = sample.step().get();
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
        assert_eq!(Sample::from(*every).step(), *every);
        assert_eq!(Sample::All.step(), NonZeroUsize::MIN);
    });
}
