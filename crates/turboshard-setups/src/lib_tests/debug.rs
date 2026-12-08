//! This module checks that debug output names the type and hides what the type
//! holds.

use bolero::check;

use super::helpers::scratch_repository::{DebugVars, block_on_future};

#[tokio::test(flavor = "multi_thread")]
async fn debug_output_counts_the_variables_and_names_the_types() {
    check!()
        .with_type::<Vec<(String, String)>>()
        .for_each(|vars| {
            block_on_future(async { DebugVars::new(vars).run_case() })
        });
}
