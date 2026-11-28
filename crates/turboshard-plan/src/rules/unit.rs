//! Units: kept tasks that share a shard, and what each one asks for.

use ascent::ascent_source;

ascent_source! {
    /// The unit rules.
    units:
    relation threshold(DurationMillis);
    relation package_rule(SamePackage);

    relation heavy(usize);
    relation candidate(usize, usize);
    relation hosts_differ(usize, usize);
    #[ds(ascent_byods_rels::eqrel)]
    relation joined(usize, usize);
    relation member(usize, usize);
    relation unit(usize);
    relation runs(usize, usize);
    relation run_ms(usize, usize, DurationMillis);
    relation unit_ms(usize, DurationMillis);
    relation unit_host(usize, CapName);
    relation unit_setup(usize, CapName);
    relation unit_pin(usize, usize);
    relation unit_out(usize, usize);
    relation unit_eligible(usize, usize);

    heavy(prior) <--
        scripted(prior), weight(prior, ms, _),
        threshold(limit), if ms > limit;
    candidate(task, dependency) <--
        reach(task, dependency), layer(task, side), layer(dependency, side),
        package(task, shared), package(dependency, shared),
        package_rule(SamePackage::Join);
    candidate(first, second) <--
        heavy(prior), waits(first, prior),
        waits(second, prior), layer(first, side), layer(second, side);

    hosts_differ(task, other) <--
        candidate(task, other), needs(task, cap), host(cap), !needs(other, cap);
    hosts_differ(task, other) <--
        candidate(task, other), needs(other, cap), host(cap), !needs(task, cap);

    joined(task, other) <-- candidate(task, other), !hosts_differ(task, other);
    member(task, task) <-- kept(task);
    member(task, other) <-- joined(task, other);
    root(task, smallest) <--
        kept(task), agg smallest = min(other) in member(task, other);

    unit(head) <-- root(_, head);
    runs(head, task) <-- root(task, head);
    runs(head, prior) <--
        root(task, head), reach(task, prior), scripted(prior);
    run_ms(head, task, ms) <-- runs(head, task), weight(task, ms, _);
    unit_ms(head, total) <--
        unit(head), agg total = sum(ms) in run_ms(head, _, ms);
    unit_host(head, cap) <-- root(task, head), needs(task, cap), host(cap);
    unit_setup(head, cap) <-- root(task, head), needs(task, cap), !host(cap);
    unit_pin(head, pool) <-- root(task, head), pinned(task, pool);
    unit_out(head, pool) <--
        root(task, head), pool(pool), !eligible(task, pool);
    unit_eligible(head, pool) <-- unit(head), pool(pool), !unit_out(head, pool);
}
