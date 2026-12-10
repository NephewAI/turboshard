//! The planner's relational logic as one Datalog program, which the planner
//! runs once per request.

mod group_pairs;
mod layer;
mod need;
mod rank;
mod request_facts;
mod select;
mod shard_ranks;
mod unit;

use std::collections::BTreeSet;
use std::time::Duration;

use ascent::aggregators::min;
use ascent::ascent;

use crate::names::{CapName, PackageName, TaskHash};
use crate::rules::units::SamePackage;
use crate::tasks::input::TaskKey;
use crate::tasks::selected::TaskVerdict;
use crate::tasks::weight::WeightSource;

pub(crate) use group_pairs::group_pairs;
pub(crate) use layer::DeferLayer;
pub(crate) use shard_ranks::ShardRanks;

ascent! {
/// The planner's Datalog program, holding one request's facts and the relations
/// derived from them.
    pub(crate) struct PlanRules;

    relation all_tasks(usize);
    relation scripted_task(usize);
    relation task_dep(usize, usize);
    relation task_package(usize, PackageName);
    relation task_weight(usize, Duration, WeightSource);
    relation missed_task(usize);
    relation waits_for(usize, usize);
    relation kept_task(usize);
    relation task_layer(usize, DeferLayer);
    relation wait_chain(usize, usize);
    relation task_needs(usize, CapName);
    relation pinned_to(usize, usize);
    relation eligible_pool(usize, usize);
    relation unit_root(usize, usize);

    include_source!(select::selection);
    include_source!(layer::layers);
    include_source!(need::needing);
    include_source!(unit::units);
}

impl PlanRules {
    /// Runs the rules to a fixed point over every fact inserted so far.
    pub(crate) fn run_to_fixpoint(mut self) -> Self {
        self.run();
        self
    }

    /// Lists the positions of the tasks in one defer layer, in ascending order.
    pub(crate) fn list_layer_tasks(&self, side: DeferLayer) -> Vec<usize> {
        let layered = self.task_layer.iter().filter(|(_, own)| *own == side);
        let tasks: BTreeSet<usize> = layered.map(|(at, _)| *at).collect();
        tasks.into_iter().collect()
    }
}
