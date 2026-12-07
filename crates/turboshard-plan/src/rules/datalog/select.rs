//! Datalog rules for selection: which tasks planning reaches and the verdict on
//! each one.

use ascent::ascent_source;

ascent_source! {
/// The Datalog rules that derive the reached, planned and judged tasks and each
/// task's verdict.
    selection:
    relation listed_task(usize);
    relation uncached_task(usize);
    relation affected_task(usize);
    relation cache_hit(usize);
    relation cache_force(CacheForce);
    relation run_is(SelectRun);
    relation uncacheable_is(UncacheableRule);

    relation reached_task(usize);
    relation planned_task(usize);
    relation judged_task(usize);
    relation judged_uncached(usize);
    relation by_run(usize, SelectRun);
    relation task_verdict(usize, TaskVerdict);

    missed_task(task) <-- all_tasks(task), !cache_hit(task);
    missed_task(task) <-- all_tasks(task), cache_force(CacheForce::On);
    waits_for(task, prior) <-- task_dep(task, prior), missed_task(prior);

    reached_task(task) <-- listed_task(task);
    reached_task(next) <--
        reached_task(task), !scripted_task(task), task_dep(task, next);
    planned_task(task) <-- reached_task(task), scripted_task(task);

    task_verdict(task, TaskVerdict::Forced) <--
        planned_task(task), cache_force(CacheForce::On);
    judged_task(task) <-- planned_task(task), cache_force(CacheForce::Off);
    judged_uncached(task) <--
        judged_task(task), uncached_task(task), run_is(run),
        if *run != SelectRun::All;
    by_run(task, *run) <--
        judged_task(task), run_is(run), !judged_uncached(task);

    task_verdict(task, TaskVerdict::Everything) <--
        by_run(task, SelectRun::All);
    task_verdict(task, TaskVerdict::Affected) <--
        by_run(task, SelectRun::Affected), affected_task(task);
    task_verdict(task, TaskVerdict::Unaffected) <--
        by_run(task, SelectRun::Affected), !affected_task(task);
    task_verdict(task, TaskVerdict::Hit) <--
        by_run(task, SelectRun::Misses), cache_hit(task);
    task_verdict(task, TaskVerdict::Missed) <--
        by_run(task, SelectRun::Misses), !cache_hit(task);

    task_verdict(task, TaskVerdict::NeverUncached) <--
        judged_uncached(task), uncacheable_is(UncacheableRule::Never);
    task_verdict(task, TaskVerdict::Uncached) <--
        judged_uncached(task), uncacheable_is(UncacheableRule::Always);
    task_verdict(task, TaskVerdict::Uncached) <--
        judged_uncached(task), uncacheable_is(UncacheableRule::Affected),
        affected_task(task);
    task_verdict(task, TaskVerdict::Unaffected) <--
        judged_uncached(task), uncacheable_is(UncacheableRule::Affected),
        !affected_task(task);
}
