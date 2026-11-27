//! Properties over generated workspaces: walks, shards in clones, drift, cancellation.

use bolero::check;

use crate::turbo::support::{Block, Budget, Edit, FixtureWorkspace, Slow};

/// How many generated workspaces each property runs.
static WALKS: Budget = Budget::of(30);
/// Clone runs.
static CLONES: Budget = Budget::of(15);
/// Failure runs.
static FAILURES: Budget = Budget::of(20);
/// Drift runs.
static DRIFT: Budget = Budget::of(20);

#[tokio::test(flavor = "multi_thread")]
async fn the_stock_and_shared_walks_give_the_same_hashes() {
    check!()
        .with_type::<FixtureWorkspace>()
        .for_each(|fixture| {
            if WALKS.spend() {
                let outcome = Block::on(fixture.walks_agree());
                assert!(outcome.is_ok(), "{outcome:?}");
            }
        });
}

#[tokio::test(flavor = "multi_thread")]
async fn shards_in_clones_make_the_next_load_hit_every_scripted_task() {
    check!()
        .with_type::<FixtureWorkspace>()
        .for_each(|fixture| {
            if CLONES.spend() {
                let outcome = Block::on(fixture.clones_fill_the_cache());
                assert!(outcome.is_ok(), "{outcome:?}");
            }
        });
}

#[tokio::test(flavor = "multi_thread")]
async fn a_shard_reports_exactly_the_subset_of_tasks_that_fail() {
    check!()
        .with_type::<FixtureWorkspace>()
        .for_each(|fixture| {
            if FAILURES.spend() {
                let outcome = Block::on(fixture.reports_failures());
                assert!(outcome.is_ok(), "{outcome:?}");
            }
        });
}

#[tokio::test(flavor = "multi_thread")]
async fn an_edit_to_a_planned_input_fails_the_shard_with_a_hash_mismatch() {
    check!().with_type::<(FixtureWorkspace, Edit)>().for_each(
        |(fixture, edit)| {
            if DRIFT.spend() {
                let outcome = Block::on(fixture.drifts(*edit));
                assert!(outcome.is_ok(), "{outcome:?}");
            }
        },
    );
}

#[test]
fn sigterm_to_a_shard_stops_its_task_processes_within_30_seconds() {
    check!().exhaustive().with_type::<Slow>().for_each(|slow| {
        let outcome = slow.terminate_shard();
        assert!(outcome.is_ok(), "{outcome:?}");
    });
}
