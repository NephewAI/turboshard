//! Properties of the durations that a cache hit records.

use bolero::check;
use rstest::rstest;
use turboshard_plan::TaskPromotion;
use turboshard_plan::{MatrixTask, PoolName, RunAttempt, RunId, TaskHash};

use super::*;
use crate::commands::StoredPlan;
use crate::commands::commands_tests::helpers::build_matrix_entry;
use crate::github::recent::{RecentTier, RunRef};

#[rstest]
#[case::the_pool_of_the_shard_that_ran_it("p#build", Some("linux"))]
#[case::a_task_that_no_shard_ran("p#lint", None)]
fn a_recorded_duration_names_the_pool_that_ran_the_task(
    #[case] task: &str,
    #[case] pool: Option<&str>,
) {
    let listed = MatrixTask {
        id: "p#build".parse().unwrap(),
        rank: Duration::ZERO,
        promotion: TaskPromotion::Regular,
        hash: None,
        parts: None,
        env: BTreeMap::new(),
    };
    let plan = StoredPlan {
        shards: vec![build_matrix_entry(vec![listed], BTreeMap::new())],
        ..StoredPlan::default()
    };
    let recent = FoundRecentPlan {
        tier: RecentTier::ThisBranch,
        run: RunRef {
            run: RunId(7),
            attempt: RunAttempt(1),
        },
        plan,
    };
    let hash = TaskHash::from("h");
    let task = task.parse().unwrap();
    let record = recent.record_duration(&task, &hash, Duration::from_secs(3));
    assert_eq!(record.pool, pool.map(PoolName::from));
    assert_eq!(record.run, RunId(7));
    assert_eq!(record.duration, Duration::from_secs(3));
}

#[test]
fn a_hit_records_a_duration_only_when_it_is_above_zero() {
    let cases = (0..3_u64, 0..3_u8);
    check!().with_generator(cases).for_each(|(millis, kind)| {
        let hash = TaskHash::from("held");
        let lookup = match kind {
            0 => Some(CacheLookup::Hit(Duration::from_millis(*millis))),
            1 => Some(CacheLookup::Miss),
            _ => None,
        };
        let answers = lookup
            .map(|each| (hash.clone(), each))
            .into_iter()
            .collect();
        let wanted = (*kind == 0 && *millis > 0)
            .then_some(Duration::from_millis(*millis));
        assert_eq!(read_hit(&answers, &hash), wanted);
    });
}
