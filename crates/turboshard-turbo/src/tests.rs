//! Properties over generated workspaces: walks, clones, drift, failures.

use crate::tests::support::CaseCount;
use bolero::check;

use self::support::{BlockOn, CaseBudget, FixtureWorkspace, WorkspaceEdit};

pub(crate) mod support;

/// How many generated workspaces each property runs.
static WALKS: CaseBudget = CaseBudget::of(CaseCount::MANY);
/// Clone runs.
static CLONES: CaseBudget = CaseBudget::of(CaseCount::SOME);
/// Failure runs.
static FAILURES: CaseBudget = CaseBudget::of(CaseCount::SOME);
/// Drift runs.
static DRIFT: CaseBudget = CaseBudget::of(CaseCount::SOME);

#[tokio::test(flavor = "multi_thread")]
async fn the_stock_and_shared_walks_give_the_same_hashes() {
    check!()
        .with_type::<FixtureWorkspace>()
        .for_each(|fixture| {
            if WALKS.spend() {
                let outcome = BlockOn::on(fixture.walks_agree());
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
                let outcome = BlockOn::on(fixture.clones_fill_the_cache());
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
                let outcome = BlockOn::on(fixture.reports_failures());
                assert!(outcome.is_ok(), "{outcome:?}");
            }
        });
}

#[tokio::test(flavor = "multi_thread")]
async fn an_edit_to_a_planned_input_fails_the_shard_with_a_hash_mismatch() {
    check!()
        .with_type::<(FixtureWorkspace, WorkspaceEdit)>()
        .for_each(|(fixture, edit)| {
            if DRIFT.spend() {
                let outcome = BlockOn::on(fixture.drifts(*edit));
                assert!(outcome.is_ok(), "{outcome:?}");
            }
        });
}

/// Runs of the signal property.
static SIGNALS: CaseBudget = CaseBudget::of(CaseCount::SOME);
/// Runs of the undefined-task property.
static UNDEFINED: CaseBudget = CaseBudget::of(CaseCount::SOME);

#[tokio::test(flavor = "multi_thread")]
async fn a_shard_signalled_before_its_end_exits_interrupted() {
    check!()
        .with_type::<FixtureWorkspace>()
        .for_each(|fixture| {
            if SIGNALS.spend() {
                let outcome = BlockOn::on(fixture.interrupted());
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
                let outcome = BlockOn::on(fixture.names_an_undefined_task());
                assert!(outcome.is_ok(), "{outcome:?}");
            }
        });
}
