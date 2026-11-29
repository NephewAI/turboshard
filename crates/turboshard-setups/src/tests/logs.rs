//! What setups write to the log and to the real step summary.

use crate::tests::support::{Budget, Cases};
use bolero::check;

use super::support::{Block, Groups, Summaries};

/// How many cases the property below runs.
static SUMMARIES: Budget = Budget::of(Cases::PLENTY);

#[tokio::test(flavor = "multi_thread")]
async fn a_steps_summary_is_appended_to_the_real_one_unchanged() {
    check!().with_type::<String>().for_each(|text| {
        if !SUMMARIES.spend() {
            return Ok(());
        }
        Block::on(Summaries::new(text).run())
    });
}

/// How many cases the property below runs.
static GROUPS: Budget = Budget::of(Cases::PLENTY);

#[tokio::test(flavor = "multi_thread")]
async fn a_group_a_step_prints_is_printed_plain_inside_the_setups_group() {
    check!().with_type::<String>().for_each(|title| {
        if !GROUPS.spend() {
            return Ok(());
        }
        Block::on(Groups::new(title).run())
    });
}
