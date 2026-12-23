//! Property tests for the shard count of runs with one long task.

use std::collections::BTreeMap;
use std::time::Duration;

use bolero::check;
use bolero_generator::TypeGenerator;

use super::helpers::TASK_SECONDS;
use crate::request::cache::RecordedDuration;
use crate::request::plan::PlanRequest;
use crate::rules::task_ram::{RamNeed, TaskRam};
use crate::runners::count::RunnerCount;
use crate::runners::profile::ShardProfile;
use crate::shards::plan::ReportCount;

/// One task of any recorded length beside tasks of the usual one.
#[derive(Debug, Clone, TypeGenerator)]
struct LongTaskCase {
    #[generator(0..60u32)]
    others: u32,
    long: RecordedDuration,
    shard: ShardProfile,
    ram: Option<RamNeed>,
}

impl LongTaskCase {
    fn build_request(&self) -> PlanRequest {
        let lasting = |duration| RecordedDuration {
            duration,
            pool: None,
            ..self.long.clone()
        };
        let tasks = ReportCount(self.others.saturating_add(1));
        let mut request = PlanRequest::from_unlimited_pool(tasks);
        let keys = request.tasks.iter().map(|(key, _)| key.clone());
        let mut records: BTreeMap<_, _> =
            keys.map(|key| (key, lasting(TASK_SECONDS))).collect();
        *records.values_mut().next().unwrap() = lasting(self.long.duration);
        request.durations = records;
        request.pools[0].shard = self.shard;
        request.task_ram = self.ram.map(|default| TaskRam {
            default,
            ..TaskRam::default()
        });
        request
    }

    fn sum_work(&self) -> Duration {
        let others = TASK_SECONDS.saturating_mul(self.others);
        others.saturating_add(self.long.duration)
    }

    /// Counts the runners that hold `work` while the longest task runs, when
    /// each holds `at_once` of it at a time.
    fn count_holders(&self, work: Duration, at_once: u32) -> u128 {
        let other = TASK_SECONDS.saturating_mul(self.others.min(1));
        let longest = self.long.duration.max(other);
        let each = longest.saturating_mul(at_once).as_millis().max(1);
        work.as_millis().div_ceil(each)
    }

    fn count_busy(&self) -> u128 {
        let work = self.sum_work();
        let places = u32::from(u8::from(self.shard.concurrency));
        let by_memory = self.ram.map_or(0, |need| {
            let held = work.saturating_mul(u32::from(need.0.get()));
            self.count_holders(held, self.shard.shared_ram().0)
        });
        self.count_holders(work, places).max(by_memory).max(1)
    }
}

#[test]
fn no_more_shards_open_than_stay_busy_until_the_longest_task_ends() {
    check!().with_type::<LongTaskCase>().for_each(|case| {
        let Ok(plan) = case.build_request().plan_shards() else {
            return;
        };
        let RunnerCount(formula) =
            RunnerCount::from_formula(case.sum_work(), &case.shard);
        let tasks = u128::from(case.others.saturating_add(1));
        let wanted = u128::from(formula).min(case.count_busy()).min(tasks);
        assert_eq!(u128::try_from(plan.shards.len()).unwrap(), wanted);
    });
}
