//! The defer split: which kept tasks this plan runs and which it leaves out.

use ascent::ascent_source;

/// Whether a kept task stays in this plan or is left to the other run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) enum Layer {
    /// This plan runs it.
    Stay,
    /// The other run runs it.
    Left,
}

ascent_source! {
    /// The defer rules.
    layers:
    relation hashed(usize, TaskKey, TaskHash);
    relation deferred_to(TaskKey, TaskHash);

    relation covered(usize);
    relation needed(usize);

    reach(task, prior) <-- kept(task), waits(task, prior);
    reach(task, next) <--
        reach(task, prior), waits(prior, next), if task != next;

    covered(task) <--
        kept(task), hashed(task, key, hash), deferred_to(key, hash);
    needed(prior) <-- kept(task), !covered(task), reach(task, prior);
    layer(task, Layer::Left) <-- covered(task), !needed(task);
    layer(task, Layer::Stay) <-- kept(task), !covered(task);
    layer(task, Layer::Stay) <-- covered(task), needed(task);
}
