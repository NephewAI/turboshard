//! The annotations that name each failed task.

use rstest::rstest;
use turboshard_setups::protocol::RunnerProtocol;

use super::FailedTasks;

#[rstest]
#[case::none(&[], "")]
#[case::with_an_error(
    &[("p#check", "boom")],
    "::error title=Failed task::p#check: boom\n"
)]
#[case::without_an_error(
    &[("p#check", "")],
    "::error title=Failed task::p#check\n"
)]
#[case::odd_characters(
    &[("a#b", "line\nbreak 100% ::notice::"), ("c#d", "x")],
    "::error title=Failed task::a#b: line%0Abreak 100%25 ::notice::\n\
     ::error title=Failed task::c#d: x\n"
)]
fn every_failed_task_is_one_annotation_naming_it_and_its_first_error(
    #[case] failed: &[(&str, &str)],
    #[case] expected: &str,
) {
    let tasks = failed
        .iter()
        .map(|(task, error)| ((*task).to_owned(), (*error).to_owned()));
    let mut protocol =
        RunnerProtocol::new(Vec::new(), Vec::new(), Vec::new(), Vec::new());
    FailedTasks(tasks.collect())
        .annotate_failed_tasks(&mut protocol)
        .unwrap();
    assert_eq!(String::from_utf8_lossy(&protocol.log), expected);
}
