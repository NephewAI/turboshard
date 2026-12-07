//! The planner's relational logic as one Datalog program, which the planner
//! runs in two passes.

mod group_pairs;
mod layer;
mod need;
mod request_facts;
mod select;
mod unit;
mod weight;

use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use ascent::aggregators::{count, min};
use ascent::ascent;

use crate::duration::{average_over, sum_durations};
use crate::names::{CapName, PackageName, TaskHash, TaskName};
use crate::request::cache::{CacheForce, RecordedDuration};
use crate::rules::select::{SelectRun, UncacheableRule};
use crate::rules::units::SamePackage;
use crate::tasks::input::TaskKey;
use crate::tasks::selected::TaskVerdict;
use crate::tasks::weight::{RuleIndex, TaskWeight, WeightSource};

pub(crate) use group_pairs::group_pairs;
pub(crate) use layer::DeferLayer;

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

    include_source!(weight::weights);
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

    /// Returns every task's weight, ordered by task position.
    pub(crate) fn task_weights(&self) -> Vec<TaskWeight> {
        let by_task: BTreeMap<usize, TaskWeight> = self
            .task_weight
            .iter()
            .map(|(at, ms, source)| {
                (
                    *at,
                    TaskWeight {
                        duration: *ms,
                        source: source.clone(),
                    },
                )
            })
            .collect();
        by_task.into_values().collect()
    }

    /// Returns the same program with the kept-task facts set to these
    /// positions.
    pub(crate) fn with_kept(mut self, kept: &[usize]) -> Self {
        self.kept_task = kept.iter().map(|at| (*at,)).collect();
        self
    }
}
