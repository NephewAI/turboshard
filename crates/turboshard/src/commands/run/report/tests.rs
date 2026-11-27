//! Properties of what a shard tells the runner.

mod support;

use bolero::check;

use self::support::Findings;

#[test]
fn each_failed_task_and_setup_is_one_annotation_one_row_and_one_failed_output()
{
    check!()
        .with_type::<Findings>()
        .for_each(Findings::published);
}
