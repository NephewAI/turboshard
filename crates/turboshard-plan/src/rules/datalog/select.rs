//! Datalog rules for selection: which tasks planning reaches and which of them
//! stay.

use ascent::ascent_source;

ascent_source! {
/// The Datalog rules that derive the reached, planned and kept tasks.
    selection:
    relation listed_task(usize);
    relation task_judgement(usize, TaskVerdict);

    relation reached_task(usize);
    relation planned_task(usize);
    relation task_verdict(usize, TaskVerdict);

    waits_for(task, prior) <-- task_dep(task, prior), missed_task(prior);

    reached_task(task) <-- listed_task(task);
    reached_task(next) <--
        reached_task(task), !scripted_task(task), task_dep(task, next);
    planned_task(task) <-- reached_task(task), scripted_task(task);

    task_verdict(task, verdict) <--
        planned_task(task), task_judgement(task, verdict);
    kept_task(task) <-- task_verdict(task, verdict), if verdict.is_kept();
}
