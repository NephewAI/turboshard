//! Property tests for the start order that the failure rates give a shard.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use bolero::check;
use bolero_generator::{TypeGenerator, produce};

use crate::request::cache::RecordedDuration;
use crate::request::plan::PlanRequest;
use crate::rules::failure::{
    FailureProbability, FailureRates, FailureThreshold, RateKey,
};
use crate::shards::matrix::{MatrixTask, TaskPromotion};
use crate::shards::plan::ReportCount;
use crate::tasks::input::TaskKey;

/// One task of a generated request: its recorded duration and the rate that
/// names its id.
#[derive(Debug, Clone, TypeGenerator)]
struct CaseTask {
    duration: RecordedDuration,
    id_rate: Option<FailureProbability>,
}

/// A generated request of independent tasks, with failure rates that name some
/// of them by id and all of them by name.
#[derive(Debug, Clone, TypeGenerator)]
struct FailureCase {
    #[generator(produce::<Vec<_>>().with().len(1usize..=8))]
    tasks: Vec<CaseTask>,
    name_rate: Option<FailureProbability>,
}

impl FailureCase {
    /// Builds the request at `threshold`, with the case's rates when `rated`.
    fn build_request(
        &self,
        rated: bool,
        threshold: FailureThreshold,
    ) -> PlanRequest {
        let count = u32::try_from(self.tasks.len()).unwrap();
        let mut request = PlanRequest::from_unlimited_pool(ReportCount(count));
        let keys: Vec<TaskKey> =
            request.tasks.iter().map(|(key, _)| key.clone()).collect();
        let mut table = FailureRates::default();
        for (key, task) in keys.iter().zip(&self.tasks) {
            request.durations.insert(key.clone(), task.duration.clone());
            if let (true, Some(rate)) = (rated, task.id_rate) {
                table.tasks.insert(RateKey::Id(key.clone()), rate);
            }
        }
        if let (true, Some(rate), Some(key)) =
            (rated, self.name_rate, keys.first())
        {
            table.tasks.insert(RateKey::Task(key.task.clone()), rate);
        }
        request.failure_rates = table;
        request.failure_threshold = threshold;
        request
    }

    /// Plans the request and returns the tasks of each shard in matrix order.
    fn plan_entries(
        &self,
        rated: bool,
        threshold: FailureThreshold,
    ) -> Vec<Vec<MatrixTask>> {
        let plan = self.build_request(rated, threshold).plan_shards().unwrap();
        plan.shards.into_iter().map(|s| s.entry.tasks).collect()
    }

    /// Returns the ids of the promoted tasks.
    fn plan_promoted(
        &self,
        rated: bool,
        threshold: FailureThreshold,
    ) -> BTreeSet<TaskKey> {
        let entries = self.plan_entries(rated, threshold);
        let tasks = entries.into_iter().flatten();
        tasks
            .filter(|task| task.promotion == TaskPromotion::Promoted)
            .map(|task| task.id)
            .collect()
    }
}

#[test]
fn a_task_is_promoted_exactly_when_its_cost_per_failure_is_under_the_bar() {
    check!()
        .with_type::<(FailureCase, FailureThreshold)>()
        .for_each(|(case, threshold)| {
            let request = case.build_request(true, *threshold);
            let wanted: BTreeMap<TaskKey, bool> = request
                .tasks
                .iter()
                .zip(&case.tasks)
                .map(|((key, _), task)| {
                    let rate = request.failure_rates.find_probability(key).0;
                    let seconds = task.duration.duration.as_secs_f64();
                    let under = seconds / rate < threshold.0.as_secs_f64();
                    (key.clone(), under)
                })
                .collect();
            let promoted = case.plan_promoted(true, *threshold);
            let listed: BTreeSet<TaskKey> = wanted
                .iter()
                .filter(|(_, promoted)| **promoted)
                .map(|(key, _)| key.clone())
                .collect();
            assert_eq!(promoted, listed);
        });
}

#[test]
fn with_a_zero_threshold_the_order_is_rank_first_whatever_the_rates() {
    check!().with_type::<FailureCase>().for_each(|case| {
        let off = FailureThreshold::default();
        let plain = case.plan_entries(false, off);
        let given = case.plan_entries(true, off);
        assert_eq!(given, plain);
        let mut tasks = given.iter().flatten();
        assert!(tasks.all(|t| t.promotion == TaskPromotion::Regular));
        let request = case.build_request(true, off);
        let time = |id: &TaskKey| request.durations[id].duration;
        for entry in &given {
            let order: Vec<_> = entry
                .iter()
                .map(|task| (Reverse(time(&task.id)), &task.id))
                .collect();
            assert!(order.is_sorted());
        }
    });
}

#[test]
fn a_larger_threshold_promotes_every_task_a_smaller_one_does() {
    check!()
        .with_type::<(FailureCase, FailureThreshold, FailureThreshold)>()
        .for_each(|(case, one, other)| {
            let (small, large) = if one <= other {
                (one, other)
            } else {
                (other, one)
            };
            let few = case.plan_promoted(true, *small);
            let many = case.plan_promoted(true, *large);
            assert!(few.is_subset(&many));
        });
}

#[test]
fn promoted_tasks_come_first_and_each_group_is_in_rank_order() {
    check!()
        .with_type::<(FailureCase, FailureThreshold)>()
        .for_each(|(case, threshold)| {
            case.plan_entries(true, *threshold)
                .iter()
                .for_each(|entry| {
                    assert!(entry.windows(2).all(|pair| {
                        pair.first().zip(pair.get(1)).is_none_or(|(a, b)| {
                            a.promotion > b.promotion
                                || (a.promotion == b.promotion
                                    && a.rank >= b.rank)
                        })
                    }));
                });
        });
}
