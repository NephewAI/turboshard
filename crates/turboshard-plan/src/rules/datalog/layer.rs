//! The defer layer type and the Datalog rules that split kept tasks between
//! this run and another.

use ascent::ascent_source;

/// Whether a kept task stays in this plan or is left to the other run, which
/// `defer-to` names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) enum DeferLayer {
    /// This plan runs the task.
    Stay,
    /// The other run runs the task.
    Left,
}

ascent_source! {
/// The Datalog rules that assign each kept task to a defer layer.
    layers:
    relation hashed_task(usize, TaskKey, TaskHash);
    relation deferred_to(TaskKey, TaskHash);

    relation covered_task(usize);
    relation needed_task(usize);

    wait_chain(task, prior) <-- kept_task(task), waits_for(task, prior);
    wait_chain(task, next) <--
        wait_chain(task, prior), waits_for(prior, next), if task != next;

    covered_task(task) <--
        kept_task(task), hashed_task(task, key, hash), deferred_to(key, hash);
    needed_task(prior) <--
        kept_task(task), !covered_task(task), wait_chain(task, prior);
    task_layer(task, DeferLayer::Left) <--
        covered_task(task), !needed_task(task);
    task_layer(task, DeferLayer::Stay) <-- kept_task(task), !covered_task(task);
    task_layer(task, DeferLayer::Stay) <--
        covered_task(task), needed_task(task);
}
