//! Properties of the rules that drop tasks the run would keep.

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
            for id in request.planned_ids() {
                let Some(task) = request.task(&id).filter(uncached) else {
                    continue;
                };
                let affected = task.scope == Scope::Affected;
                let want = match rule {
                    Uncacheable::Always => true,
                    Uncacheable::Affected => affected,
                    Uncacheable::Never => false,
                };
                assert_eq!(kept.contains(&id), want);
            }
        },
    );
}

#[test]
fn sample_keeps_every_nth_task_of_those_selected() {
    check!().with_type::<(PlanRequest, Sample)>().for_each(
        |(request, sample)| {
            let all = PlanRequest {
                sample: Sample(0),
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
            let every = usize::try_from(sample.0).unwrap_or(1).max(1);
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
