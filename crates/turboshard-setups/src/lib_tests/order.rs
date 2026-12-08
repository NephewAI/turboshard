//! This module checks that a setup that reads another setup's output starts
//! after it.

use bolero::check;

use super::helpers::scratch_repository::{OrderedCase, block_on_future};

#[tokio::test(flavor = "multi_thread")]
async fn a_setup_that_reads_an_output_or_is_after_another_starts_after_it() {
    check!()
        .with_generator(0_u8..2)
        .exhaustive()
        .for_each(|pick| block_on_future(OrderedCase::new(*pick).run_case()));
}
