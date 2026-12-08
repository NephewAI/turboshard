//! Property tests for the rules that drop tasks the run would keep.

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
