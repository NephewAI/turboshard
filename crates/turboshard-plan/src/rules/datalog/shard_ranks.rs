//! The Datalog program that ranks the tasks of one shard.

use std::collections::BTreeMap;
use std::time::Duration;

use ascent::lattice::ord_lattice::OrdLattice;

pub(crate) use ascent_programs::ShardRanks;

/// The module that holds the ascent programs, where generated code is exempt
/// from the lints that it trips.
#[allow(
    clippy::type_complexity,
    clippy::used_underscore_binding,
    clippy::unwrap_used
)]
mod ascent_programs {
    use std::time::Duration;

    use ascent::ascent;
    use ascent::lattice::ord_lattice::OrdLattice;

    ascent! {
    /// The Datalog program that gives each task of one shard its upward rank.
        pub(crate) struct ShardRanks;

        relation task_weight(usize, Duration);
        relation waits_on(usize, usize);
        lattice task_rank(usize, OrdLattice<Duration>);

        task_rank(task, OrdLattice(*own)) <-- task_weight(task, own);
        task_rank(prior, OrdLattice(own.saturating_add(rank.0))) <--
            waits_on(task, prior), task_weight(prior, own),
            task_rank(task, rank);
    }
}

impl ShardRanks {
    /// Maps each weighted task to its rank: its own time plus the largest rank
    /// among the tasks that wait on it. The wait edges must be acyclic.
    pub(crate) fn rank_tasks(
        weights: Vec<(usize, Duration)>,
        waits: Vec<(usize, usize)>,
    ) -> BTreeMap<usize, Duration> {
        let mut program = Self::default();
        program.task_weight = weights;
        program.waits_on = waits;
        program.run();
        let ranks = program.task_rank.iter();
        ranks
            .map(|(at, rank): &(usize, OrdLattice<Duration>)| (*at, rank.0))
            .collect()
    }
}
