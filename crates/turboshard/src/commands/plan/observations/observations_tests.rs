//! Properties of the durations that a cache hit records.

use bolero::check;
use rstest::rstest;
use turboshard_plan::TaskPromotion;
use turboshard_plan::{MatrixTask, PoolName, RunAttempt, RunId, TaskHash};

use super::*;
use crate::commands::StoredPlan;
use crate::commands::commands_tests::helpers::build_matrix_entry;
use crate::github::recent::{RecentTier, RunRef};

/// Builds the plan of a recent run that lists `p#build` at `hash`, and whose
/// shard on the pool `linux` ran it when `has_run`.
fn build_recent(run: u64, hash: &str, has_run: bool) -> FoundRecentPlan {
    let task = MatrixTask {
        id: "p#build".parse().unwrap(),
        rank: Duration::ZERO,
        promotion: TaskPromotion::Regular,
        hash: Some(TaskHash::from(hash)),
        parts: None,
        env: BTreeMap::new(),
    };
    let hashes = BTreeMap::from([(task.id.clone(), TaskHash::from(hash))]);
    let tasks = has_run.then_some(task).into_iter().collect();
    FoundRecentPlan {
        tier: RecentTier::ThisBranch,
        run: RunRef {
            run: RunId(run),
            attempt: RunAttempt(1),
        },
        plan: StoredPlan {
            shards: vec![build_matrix_entry(tasks, BTreeMap::new())],
            hashes,
            ..StoredPlan::default()
        },
    }
}

#[rstest]
#[case::the_run_that_ran_it(
    vec![build_recent(7, "held", true)],
    7,
    Some("linux")
)]
#[case::a_task_that_no_listed_run_ran(
    vec![build_recent(7, "held", false)],
    7,
    None
)]
#[case::the_older_run_when_the_newer_never_finished_it(
    vec![build_recent(9, "cancelled", true), build_recent(7, "held", true)],
    7,
    Some("linux")
)]
#[case::the_newer_hit_with_the_pool_of_the_run_that_ran_it(
    vec![build_recent(9, "held", false), build_recent(7, "held", true)],
    9,
    Some("linux")
)]
fn a_duration_comes_from_the_first_run_with_a_hit(
    #[case] recent: Vec<FoundRecentPlan>,
    #[case] run: u64,
    #[case] pool: Option<&str>,
) {
    let held = CacheLookup::Hit(Duration::from_secs(3));
    let answers = BTreeMap::from([
        (TaskHash::from("held"), held),
        (TaskHash::from("cancelled"), CacheLookup::Miss),
    ]);
    let durations = list_recorded_durations(&recent, &answers);
    let wanted = RecordedDuration {
        duration: Duration::from_secs(3),
        pool: pool.map(PoolName::from),
        hash: TaskHash::from("held"),
        run: RunId(run),
    };
    let task: TaskKey = "p#build".parse().unwrap();
    assert_eq!(durations, BTreeMap::from([(task, wanted)]));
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
