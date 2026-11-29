//! What setups write to the log and to the real step summary.

use crate::tests::support::{CaseBudget, CaseCount};
use bolero::check;

use super::support::{BlockingRuntime, GroupedLog, StepSummaries};

/// How many cases the property below runs.
static SUMMARIES: CaseBudget = CaseBudget::from_cases(CaseCount::PLENTY);

#[tokio::test(flavor = "multi_thread")]
async fn a_steps_summary_is_appended_to_the_real_one_unchanged() {
    check!().with_type::<String>().for_each(|text| {
        if !SUMMARIES.try_spend_case() {
            return Ok(());
        }
        BlockingRuntime::block_on_future(StepSummaries::new(text).run_case())
    });
}

/// How many cases the property below runs.
static GROUPS: CaseBudget = CaseBudget::from_cases(CaseCount::PLENTY);

#[tokio::test(flavor = "multi_thread")]
async fn a_group_a_step_prints_is_printed_plain_inside_the_setups_group() {
    check!().with_type::<String>().for_each(|title| {
        if !GROUPS.try_spend_case() {
            return Ok(());
        }
        BlockingRuntime::block_on_future(GroupedLog::new(title).run_case())
    });
}
