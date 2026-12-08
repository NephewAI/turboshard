//! This module checks steps that are skipped, that fail or that are let
//! through.

use bolero::check;

use super::helpers::scratch_repository::{
    TolerantSetup, VanishedFiles, block_on_future,
};

#[tokio::test(flavor = "multi_thread")]
async fn a_step_is_skipped_by_its_if_and_its_failure_counts_unless_tolerated() {
    check!()
        .with_generator((0_usize..4, 0_usize..4))
        .exhaustive()
        .for_each(|(when, tolerate)| {
            block_on_future(TolerantSetup::new(*when, *tolerate).run_case())
        });
}

#[tokio::test(flavor = "multi_thread")]
async fn a_step_that_removes_its_files_fails_its_setup_on_reading_them_back() {
    check!()
        .with_type::<bool>()
        .exhaustive()
        .for_each(|removes| {
            block_on_future(VanishedFiles::new(*removes).run_case())
        });
}
