//! Needs, pins and the pools each kept task may run on.

use ascent::ascent_source;

ascent_source! {
    /// The needs and eligibility rules.
    needing:
    relation tagged(usize, CapName);
    relation pin(usize, usize);
    relation host(CapName);
    relation pool(usize);
    relation has(usize, CapName);
    relation refuses(usize, CapName);

    relation lacks(usize, usize);
    relation blocked(usize, usize);
    relation foreign(usize, usize);

    needs(task, cap) <-- tagged(task, cap);
    needs(task, cap) <-- waits(task, prior), needs(prior, cap);

    pinned(task, pool) <-- pin(task, pool);
    pinned(task, pool) <-- waits(task, prior), pinned(prior, pool);

    lacks(task, pool) <--
        kept(task), needs(task, cap), host(cap), pool(pool),
        !has(pool, cap);
    blocked(task, pool) <-- kept(task), needs(task, cap), refuses(pool, cap);
    foreign(task, pool) <--
        kept(task), pinned(task, wanted), pool(pool), if wanted != pool;
    eligible(task, pool) <--
        kept(task), pool(pool),
        !lacks(task, pool), !blocked(task, pool), !foreign(task, pool);
}
