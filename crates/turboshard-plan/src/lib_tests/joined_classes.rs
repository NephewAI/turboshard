//! Property tests for classes that share a runner when their work is small.

use std::time::Duration;

use bolero::check;

use super::helpers::{TASK_SECONDS, capped_runners};
use crate::request::plan::PlanRequest;
use crate::runners::fleet::FreeRunners;
use crate::runners::max::MaxRunners;
use crate::shards::plan::ReportCount;

#[test]
fn classes_share_a_shard_only_when_their_work_fills_fewer_than_one_each() {
    check!()
        .with_type::<(u8, u8, FreeRunners, Option<MaxRunners>, u16)>()
        .for_each(|(pinned, loose, free, cap, minimum)| {
            let pinned = ReportCount(u32::from(*pinned));
            let loose = ReportCount(u32::from(*loose));
            let mut request =
                PlanRequest::from_shared_pool(pinned, loose, *free);
            request.max = *cap;
            request.min_shard_work = Duration::from_secs(u64::from(*minimum));
            let plan = request.plan_shards().unwrap();
            let total = ReportCount(pinned.0.saturating_add(loose.0));
            let work = TASK_SECONDS.saturating_mul(total.0).as_secs();
            let held = work.checked_div(u64::from(*minimum));
            let held = held.map_or(u64::MAX, |shards| shards.max(1));
            let wanted = capped_runners(total, *cap);
            let most = u64::try_from(wanted).unwrap().min(held);
            let shards = u64::try_from(plan.shards.len()).unwrap();
            assert!(shards <= most);
            assert_eq!(shards > 0, total.0 > 0);
            assert_eq!(plan.tasks.len(), usize::try_from(total.0).unwrap());
            assert!(pinned.0 == 0 || plan.shards_on("starsling").0 > 0);
            let has_both = pinned.0 > 0 && loose.0 > 0 && free.0 > 0;
            assert!(!has_both || most < 2 || plan.shards_on("trx").0 > 0);
        });
}
