//! Selection: which tasks planning reaches, and each one's verdict.

use ascent::ascent_source;

ascent_source! {
    /// The selection rules.
    selection:
    relation listed(usize);
    relation uncached(usize);
    relation affected(usize);
    relation hit(usize);
    relation forced(CacheForce);
    relation run_is(SelectRun);
    relation uncacheable_is(UncacheableRule);

    relation reached(usize);
    relation planned(usize);
    relation judged(usize);
    relation judged_uncached(usize);
    relation by_run(usize, SelectRun);
    relation verdict(usize, TaskVerdict);

    missed(task) <-- task(task), !hit(task);
    missed(task) <-- task(task), forced(CacheForce::On);
    waits(task, prior) <-- dep(task, prior), missed(prior);

    reached(task) <-- listed(task);
    reached(next) <-- reached(task), !scripted(task), dep(task, next);
    planned(task) <-- reached(task), scripted(task);

    verdict(task, TaskVerdict::Forced) <--
        planned(task), forced(CacheForce::On);
    judged(task) <-- planned(task), forced(CacheForce::Off);
    judged_uncached(task) <--
        judged(task), uncached(task), run_is(run), if *run != SelectRun::All;
    by_run(task, *run) <-- judged(task), run_is(run), !judged_uncached(task);

    verdict(task, TaskVerdict::Everything) <-- by_run(task, SelectRun::All);
    verdict(task, TaskVerdict::Affected) <--
        by_run(task, SelectRun::Affected), affected(task);
    verdict(task, TaskVerdict::Unaffected) <--
        by_run(task, SelectRun::Affected), !affected(task);
    verdict(task, TaskVerdict::Hit) <--
        by_run(task, SelectRun::Misses), hit(task);
    verdict(task, TaskVerdict::Missed) <--
        by_run(task, SelectRun::Misses), !hit(task);

    verdict(task, TaskVerdict::NeverUncached) <--
        judged_uncached(task), uncacheable_is(UncacheableRule::Never);
    verdict(task, TaskVerdict::Uncached) <--
        judged_uncached(task), uncacheable_is(UncacheableRule::Always);
    verdict(task, TaskVerdict::Uncached) <--
        judged_uncached(task), uncacheable_is(UncacheableRule::Affected),
        affected(task);
    verdict(task, TaskVerdict::Unaffected) <--
        judged_uncached(task), uncacheable_is(UncacheableRule::Affected),
        !affected(task);
}
