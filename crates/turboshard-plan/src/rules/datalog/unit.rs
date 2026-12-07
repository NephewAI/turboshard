//! Datalog rules for units: the kept tasks that share a shard, and the needs of
//! each unit.

use ascent::ascent_source;

ascent_source! {
/// The Datalog rules that join tasks into units and derive each unit's weight
/// and needs.
    units:
    relation shared_threshold(Duration);
    relation package_rule(SamePackage);

    relation heavy_task(usize);
    relation join_candidate(usize, usize);
    relation hosts_differ(usize, usize);
    #[ds(ascent_byods_rels::eqrel)]
    relation joined_pair(usize, usize);
    relation unit_member(usize, usize);
    relation unit_head(usize);
    relation unit_run(usize, usize);
    relation run_ms(usize, usize, Duration);
    relation unit_ms(usize, Duration);
    relation unit_host(usize, CapName);
    relation unit_setup(usize, CapName);
    relation unit_pin(usize, usize);
    relation unit_out(usize, usize);
    relation unit_eligible(usize, usize);

    heavy_task(prior) <--
        scripted_task(prior), task_weight(prior, ms, _),
        shared_threshold(limit), if ms > limit;
    join_candidate(task, dependency) <--
        wait_chain(task, dependency), task_layer(task, side),
        task_layer(dependency, side),
        task_package(task, shared), task_package(dependency, shared),
        package_rule(SamePackage::Join);
    join_candidate(first, second) <--
        heavy_task(prior), waits_for(first, prior),
        waits_for(second, prior), task_layer(first, side),
        task_layer(second, side);

    hosts_differ(task, other) <--
        join_candidate(task, other), task_needs(task, cap), host_cap(cap),
        !task_needs(other, cap);
    hosts_differ(task, other) <--
        join_candidate(task, other), task_needs(other, cap), host_cap(cap),
        !task_needs(task, cap);

    joined_pair(task, other) <--
        join_candidate(task, other), !hosts_differ(task, other);
    unit_member(task, task) <-- kept_task(task);
    unit_member(task, other) <-- joined_pair(task, other);
    unit_root(task, smallest) <--
        kept_task(task), agg smallest = min(other) in unit_member(task, other);

    unit_head(head) <-- unit_root(_, head);
    unit_run(head, task) <-- unit_root(task, head);
    unit_run(head, prior) <--
        unit_root(task, head), wait_chain(task, prior), scripted_task(prior);
    run_ms(head, task, ms) <-- unit_run(head, task), task_weight(task, ms, _);
    unit_ms(head, total) <--
        unit_head(head), agg total = sum_durations(ms) in run_ms(head, _, ms);
    unit_host(head, cap) <--
        unit_root(task, head), task_needs(task, cap), host_cap(cap);
    unit_setup(head, cap) <--
        unit_root(task, head), task_needs(task, cap), !host_cap(cap);
    unit_pin(head, pool) <-- unit_root(task, head), pinned_to(task, pool);
    unit_out(head, pool) <--
        unit_root(task, head), pool_at(pool), !eligible_pool(task, pool);
    unit_eligible(head, pool) <--
        unit_head(head), pool_at(pool), !unit_out(head, pool);
}
