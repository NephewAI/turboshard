//! Properties over generated workspaces: walks, clones, drift, failures.

use crate::tests::support::Cases;
use bolero::check;

use self::support::{Block, Budget, Edit, FixtureWorkspace};

pub(crate) mod support;

/// How many generated workspaces each property runs.
static WALKS: Budget = Budget::of(Cases::MANY);
/// Clone runs.
static CLONES: Budget = Budget::of(Cases::SOME);
/// Failure runs.
static FAILURES: Budget = Budget::of(Cases::SOME);
/// Drift runs.
static DRIFT: Budget = Budget::of(Cases::SOME);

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

/// Runs of the signal property.
static SIGNALS: Budget = Budget::of(Cases::SOME);
/// Runs of the undefined-task property.
static UNDEFINED: Budget = Budget::of(Cases::SOME);

#[tokio::test(flavor = "multi_thread")]
async fn a_shard_signalled_before_its_end_exits_interrupted() {
    check!()
        .with_type::<FixtureWorkspace>()
        .for_each(|fixture| {
            if SIGNALS.spend() {
                let outcome = Block::on(fixture.interrupted());
                assert!(outcome.is_ok(), "{outcome:?}");
            }
        });
}

#[tokio::test(flavor = "multi_thread")]
async fn a_shard_that_names_an_undefined_task_fails_to_run() {
    check!()
        .with_type::<FixtureWorkspace>()
        .for_each(|fixture| {
            if UNDEFINED.spend() {
                let outcome = Block::on(fixture.names_an_undefined_task());
                assert!(outcome.is_ok(), "{outcome:?}");
            }
        });
}
