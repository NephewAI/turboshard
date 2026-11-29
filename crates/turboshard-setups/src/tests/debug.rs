//! Debug output names the type and hides what it holds.

use bolero::check;

use super::support::{BlockingRuntime, DebugVars};

#[tokio::test(flavor = "multi_thread")]
async fn debug_output_counts_the_variables_and_names_the_types() {
    check!()
        .with_type::<Vec<(String, String)>>()
        .for_each(|vars| {
            BlockingRuntime::block_on_future(async {
                DebugVars::new(vars).run_case()
            })
        });
}
