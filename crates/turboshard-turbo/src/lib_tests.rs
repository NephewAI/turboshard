//! Properties over generated workspaces: walks, clones, hash drift and
//! failures.

use bolero::check;

use self::helpers::workspace_runs::{
    FixtureWorkspace, WorkspaceEdit, block_on_case,
};

pub(crate) mod helpers;
mod shard_modes;

#[tokio::test(flavor = "multi_thread")]
async fn the_stock_and_shared_walks_give_the_same_hashes() {
    check!()
        .with_type::<FixtureWorkspace>()
        .with_iterations(12)
        .for_each(|fixture| {
            let outcome = block_on_case(fixture.walks_agree());
            assert!(outcome.is_ok(), "{outcome:?}");
        });
}

#[tokio::test(flavor = "multi_thread")]
async fn shards_in_clones_make_the_next_load_hit_every_scripted_task() {
    check!()
        .with_type::<FixtureWorkspace>()
        .with_iterations(12)
        .for_each(|fixture| {
            let outcome = block_on_case(fixture.clones_fill_the_cache());
            assert!(outcome.is_ok(), "{outcome:?}");
        });
}

#[tokio::test(flavor = "multi_thread")]
async fn a_shard_reports_exactly_the_subset_of_tasks_that_fail() {
    check!()
        .with_type::<FixtureWorkspace>()
        .with_iterations(12)
        .for_each(|fixture| {
            let outcome = block_on_case(fixture.reports_failures());
            assert!(outcome.is_ok(), "{outcome:?}");
        });
}

#[tokio::test(flavor = "multi_thread")]
async fn an_edit_to_a_planned_input_fails_the_shard_with_a_hash_mismatch() {
    check!()
        .with_type::<(FixtureWorkspace, WorkspaceEdit)>()
        .with_iterations(12)
        .for_each(|(fixture, edit)| {
            let outcome = block_on_case(fixture.run_on_edited_clone(*edit));
            assert!(outcome.is_ok(), "{outcome:?}");
        });
}

#[tokio::test(flavor = "multi_thread")]
async fn a_shard_signalled_before_its_end_exits_interrupted() {
    check!()
        .with_type::<FixtureWorkspace>()
        .with_iterations(12)
        .for_each(|fixture| {
            let outcome = block_on_case(fixture.run_interrupted());
            assert!(outcome.is_ok(), "{outcome:?}");
        });
}

#[tokio::test(flavor = "multi_thread")]
async fn a_shard_that_names_an_undefined_task_fails_to_run() {
    check!()
        .with_type::<FixtureWorkspace>()
        .with_iterations(12)
        .for_each(|fixture| {
            let outcome = block_on_case(fixture.names_an_undefined_task());
            assert!(outcome.is_ok(), "{outcome:?}");
        });
}
