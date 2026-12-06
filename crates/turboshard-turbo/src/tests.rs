//! Properties over generated workspaces: walks, clones, drift, failures.

use bolero::check;

use self::support::{
    CaseBudget, CaseCount, FixtureWorkspace, WorkspaceEdit, block_on_case,
};

pub(crate) mod support;

/// Cases the property runs.
static CASES: CaseBudget = CaseBudget::with_cases(CaseCount::SOME);

/// Cases the property runs.
static CASES2: CaseBudget = CaseBudget::with_cases(CaseCount::SOME);

/// Cases the property runs.
static CASES3: CaseBudget = CaseBudget::with_cases(CaseCount::SOME);

/// Cases the property runs.
static CASES4: CaseBudget = CaseBudget::with_cases(CaseCount::SOME);

/// Cases the property runs.
static CASES5: CaseBudget = CaseBudget::with_cases(CaseCount::SOME);

/// Cases the property runs.
static CASES6: CaseBudget = CaseBudget::with_cases(CaseCount::SOME);

#[tokio::test(flavor = "multi_thread")]
async fn the_stock_and_shared_walks_give_the_same_hashes() {
    check!()
        .with_type::<FixtureWorkspace>()
        .for_each(|fixture| {
            if CASES.spend_case() {
                let outcome = block_on_case(fixture.walks_agree());
                assert!(outcome.is_ok(), "{outcome:?}");
            }
        });
}

#[tokio::test(flavor = "multi_thread")]
async fn shards_in_clones_make_the_next_load_hit_every_scripted_task() {
    check!()
        .with_type::<FixtureWorkspace>()
        .for_each(|fixture| {
            if CASES2.spend_case() {
                let outcome = block_on_case(fixture.clones_fill_the_cache());
                assert!(outcome.is_ok(), "{outcome:?}");
            }
        });
}

#[tokio::test(flavor = "multi_thread")]
async fn a_shard_reports_exactly_the_subset_of_tasks_that_fail() {
    check!()
        .with_type::<FixtureWorkspace>()
        .for_each(|fixture| {
            if CASES3.spend_case() {
                let outcome = block_on_case(fixture.reports_failures());
                assert!(outcome.is_ok(), "{outcome:?}");
            }
        });
}

#[tokio::test(flavor = "multi_thread")]
async fn an_edit_to_a_planned_input_fails_the_shard_with_a_hash_mismatch() {
    check!()
        .with_type::<(FixtureWorkspace, WorkspaceEdit)>()
        .for_each(|(fixture, edit)| {
            if CASES4.spend_case() {
                let outcome = block_on_case(fixture.run_on_edited_clone(*edit));
                assert!(outcome.is_ok(), "{outcome:?}");
            }
        });
}

#[tokio::test(flavor = "multi_thread")]
async fn a_shard_signalled_before_its_end_exits_interrupted() {
    check!()
        .with_type::<FixtureWorkspace>()
        .for_each(|fixture| {
            if CASES5.spend_case() {
                let outcome = block_on_case(fixture.run_interrupted());
                assert!(outcome.is_ok(), "{outcome:?}");
            }
        });
}

#[tokio::test(flavor = "multi_thread")]
async fn a_shard_that_names_an_undefined_task_fails_to_run() {
    check!()
        .with_type::<FixtureWorkspace>()
        .for_each(|fixture| {
            if CASES6.spend_case() {
                let outcome = block_on_case(fixture.names_an_undefined_task());
                assert!(outcome.is_ok(), "{outcome:?}");
            }
        });
}
