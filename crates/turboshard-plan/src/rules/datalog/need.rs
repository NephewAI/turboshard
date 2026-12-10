//! Datalog rules for the capabilities each task needs, its pool pins and its
//! eligible pools.

use ascent::ascent_source;

ascent_source! {
/// The Datalog rules that derive each task's needs, pins and eligible pools.
    needing:
    relation need_tag(usize, CapName);
    relation requested_pin(usize, usize);
    relation host_cap(CapName);
    relation pool_at(usize);
    relation pool_has(usize, CapName);
    relation pool_refuses(usize, CapName);
    relation pair_to_check(usize, usize);
    relation lacks_pair(usize, usize, usize);
    relation shareable(usize, usize);
    relation shared_run(usize, usize);

    relation lacks_pool(usize, usize);
    relation blocked_pool(usize, usize);
    relation foreign_pool(usize, usize);

    task_needs(task, cap) <-- need_tag(task, cap);
    task_needs(task, cap) <-- shared_run(task, prior), need_tag(prior, cap);

    pair_to_check(task, prior) <-- wait_chain(task, prior);
    pair_to_check(prior, next) <-- waits_for(prior, next);
    lacks_pair(task, prior, pool) <--
        pair_to_check(task, prior), pool_at(pool), need_tag(task, cap),
        host_cap(cap), !pool_has(pool, cap);
    lacks_pair(task, prior, pool) <--
        pair_to_check(task, prior), pool_at(pool), need_tag(prior, cap),
        host_cap(cap), !pool_has(pool, cap);
    shareable(task, prior) <--
        pair_to_check(task, prior), pool_at(pool), !lacks_pair(task, prior,
        pool);

    shared_run(task, prior) <--
        kept_task(task), waits_for(task, prior), shareable(task, prior);
    shared_run(task, next) <--
        shared_run(task, prior), waits_for(prior, next),
        shareable(prior, next), shareable(task, next), if task != next;

    pinned_to(task, pool) <-- requested_pin(task, pool);
    pinned_to(task, pool) <-- waits_for(task, prior), pinned_to(prior, pool);

    lacks_pool(task, pool) <--
        kept_task(task), task_needs(task, cap), host_cap(cap), pool_at(pool),
        !pool_has(pool, cap);
    blocked_pool(task, pool) <--
        kept_task(task), task_needs(task, cap), pool_refuses(pool, cap);
    foreign_pool(task, pool) <--
        kept_task(task), pinned_to(task, wanted), pool_at(pool),
        if wanted != pool;
    eligible_pool(task, pool) <--
        kept_task(task), pool_at(pool),
        !lacks_pool(task, pool), !blocked_pool(task, pool), !foreign_pool(task,
        pool);
}
