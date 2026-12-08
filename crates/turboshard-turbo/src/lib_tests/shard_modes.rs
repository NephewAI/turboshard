//! Properties of shards that fail or are forced, and of loads with persistent
//! tasks.

use bolero::check;

use super::helpers::workspace_runs::{FixtureWorkspace, block_on_case};

#[tokio::test(flavor = "multi_thread")]
async fn a_failed_task_stops_only_the_tasks_that_depend_on_it() {
    check!()
        .with_type::<FixtureWorkspace>()
        .with_iterations(12)
        .for_each(|fixture| {
            let outcome = block_on_case(
                fixture.with_independent_failures().reports_failures(),
            );
            assert!(outcome.is_ok(), "{outcome:?}");
        });
}

#[tokio::test(flavor = "multi_thread")]
async fn a_forced_shard_reruns_what_an_unforced_one_replays_from_the_cache() {
    check!()
        .with_type::<(FixtureWorkspace, bool)>()
        .with_iterations(12)
        .for_each(|(fixture, forced)| {
            let outcome = block_on_case(fixture.replays_unless_forced(*forced));
            assert!(outcome.is_ok(), "{outcome:?}");
        });
}

#[tokio::test(flavor = "multi_thread")]
async fn a_load_runs_nothing_so_persistent_tasks_never_exceed_the_concurrency()
{
    check!()
        .with_generator(10..12usize)
        .exhaustive()
        .for_each(|count| {
            let outcome = block_on_case(
                FixtureWorkspace::loads_persistent_builds(*count),
            );
            assert!(outcome.is_ok(), "{outcome:?}");
        });
}
