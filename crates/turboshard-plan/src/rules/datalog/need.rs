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
    relation served_apart(usize, usize, CapName);

    relation lacks_pool(usize, usize);
    relation blocked_pool(usize, usize);
    relation foreign_pool(usize, usize);

    task_needs(task, cap) <-- need_tag(task, cap);
    served_apart(task, prior, cap) <--
        waits_for(task, prior), kept_task(prior), host_cap(cap),
        need_tag(task, own), host_cap(own), if own != cap;
    task_needs(task, cap) <--
        waits_for(task, prior), task_needs(prior, cap),
        !served_apart(task, prior, cap);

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
