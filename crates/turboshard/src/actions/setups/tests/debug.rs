//! Debug output names the type and hides what it holds.

use bolero::check;

use super::support::{Block, Debugs};

#[tokio::test(flavor = "multi_thread")]
async fn debug_output_counts_the_variables_and_names_the_types() {
    check!()
        .with_type::<Vec<(String, String)>>()
        .for_each(|vars| Block::on(async { Debugs::new(vars).run() }));
}
