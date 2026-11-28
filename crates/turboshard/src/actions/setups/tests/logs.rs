//! What setups write to the log and to the real step summary.

use bolero::check;

use super::support::{Block, Groups, Summaries};

#[tokio::test(flavor = "multi_thread")]
async fn a_steps_summary_is_appended_to_the_real_one_unchanged() {
    check!()
        .with_type::<String>()
        .for_each(|text| Block::on(Summaries::new(text).run()));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_group_a_step_prints_is_printed_plain_inside_the_setups_group() {
    check!()
        .with_type::<String>()
        .for_each(|title| Block::on(Groups::new(title).run()));
}
