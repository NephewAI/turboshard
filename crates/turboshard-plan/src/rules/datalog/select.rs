//! Datalog rules for selection: which tasks planning reaches and which of them
//! stay.

use ascent::ascent_source;

ascent_source! {
/// The Datalog rules that derive the reached, planned and kept tasks.
    selection:
    relation listed_task(usize);
    relation task_judgement(usize, TaskVerdict);
    relation trace_candidate(usize);
    relation trace_enforced(usize);

    relation reached_task(usize);
    relation planned_task(usize);
    relation base_verdict(usize, TaskVerdict);
    relation base_kept(usize);
    relation needs_output(usize, usize);
    relation trace_keeps(usize);
    relation traced_task(usize);
    relation trace_skipped(usize);
    relation task_verdict(usize, TaskVerdict);

    waits_for(task, prior) <-- task_dep(task, prior), missed_task(prior);

    reached_task(task) <-- listed_task(task);
    reached_task(next) <--
        reached_task(task), !scripted_task(task), task_dep(task, next);
    planned_task(task) <-- reached_task(task), scripted_task(task);

    base_verdict(task, verdict) <--
        planned_task(task), task_judgement(task, verdict);
    base_kept(task) <-- base_verdict(task, verdict), if verdict.is_kept();

    needs_output(task, prior) <-- task_dep(task, prior);
    needs_output(task, prior) <--
        task_dep(task, mid), !scripted_task(mid), needs_output(mid, prior);

    trace_keeps(prior) <--
        trace_candidate(prior), needs_output(task, prior), base_kept(task),
        !trace_candidate(task);
    trace_keeps(prior) <--
        trace_candidate(prior), needs_output(task, prior), trace_keeps(task);
    traced_task(task) <--
        trace_candidate(task), planned_task(task), !trace_keeps(task);
    trace_skipped(task) <-- traced_task(task), trace_enforced(task);

    task_verdict(task, TaskVerdict::Traced) <-- trace_skipped(task);
    task_verdict(task, verdict) <--
        base_verdict(task, verdict), !trace_skipped(task);
    kept_task(task) <-- task_verdict(task, verdict), if verdict.is_kept();
}
