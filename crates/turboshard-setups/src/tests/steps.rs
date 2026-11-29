//! Steps that are skipped, fail or are let through.

use bolero::check;

use super::support::{BlockingRuntime, TolerantSetup};

#[tokio::test(flavor = "multi_thread")]
async fn a_step_is_skipped_by_its_if_and_its_failure_counts_unless_tolerated() {
    check!()
        .with_generator((0_usize..4, 0_usize..4))
        .exhaustive()
        .for_each(|(when, tolerate)| {
            BlockingRuntime::block_on_future(
                TolerantSetup::new(*when, *tolerate).run_case(),
            )
        });
}
