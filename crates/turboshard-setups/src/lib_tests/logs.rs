//! This module checks what setups write to the log and to the real step
//! summary.

use bolero::check;

use super::helpers::scratch_repository::{
    GroupedLog, StepSummaries, block_on_future,
};

#[tokio::test(flavor = "multi_thread")]
async fn a_steps_summary_is_appended_to_the_real_one_unchanged() {
    check!()
        .with_type::<String>()
        .with_iterations(16)
        .for_each(|text| block_on_future(StepSummaries::new(text).run_case()));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_group_a_step_prints_is_printed_plain_inside_the_setups_group() {
    check!()
        .with_type::<String>()
        .with_iterations(16)
        .for_each(|title| block_on_future(GroupedLog::new(title).run_case()));
}
