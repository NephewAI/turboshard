//! Finding and reading a run's summary, and the accessors of a summary task.

use std::path::Path;

use bolero::check;
use rstest::rstest;

use super::{SummaryPaths, SummaryTask, TaskExitCode};
use crate::TurboError;

/// What turbo leaves at the summary path during the run.
type Leave = fn(&Path);

/// Tells whether an error is the one that the summary's state causes.
type Names = fn(&TurboError) -> bool;

#[rstest]
#[case::nothing(
    |_: &Path| {},
    |error: &TurboError| matches!(error, TurboError::SummaryMissing)
)]
#[case::a_directory(
    |path: &Path| std::fs::create_dir_all(path).unwrap(),
    |error: &TurboError| matches!(error, TurboError::Io(_))
)]
#[case::junk(
    |path: &Path| std::fs::write(path, "x{not json").unwrap(),
    |error: &TurboError| matches!(error, TurboError::Json(_))
)]
fn a_summary_that_is_missing_unreadable_or_not_json_says_which(
    #[case] leave: Leave,
    #[case] names: Names,
) {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let before = SummaryPaths::list_summary_paths(root).unwrap();
    let runs = root.join(".turbo").join("runs");
    std::fs::create_dir_all(&runs).unwrap();
    leave(&runs.join("run.json"));
    let error = SummaryPaths::list_summary_paths(root)
        .unwrap()
        .read_newest_since(&before)
        .unwrap_err();
    assert!(names(&error), "{error:?}");
}

#[test]
fn a_task_reports_its_exit_code_its_error_and_whether_it_failed() {
    check!().with_type::<SummaryTask>().for_each(|task| {
        let run = task.execution.as_ref();
        assert_eq!(task.exit_status(), run.and_then(|run| run.exit_code));
        let error = run.and_then(|run| run.error.clone());
        assert_eq!(task.error_line(), error.unwrap_or_default());
        let failed =
            run.is_some_and(|run| run.exit_code != Some(TaskExitCode(0)));
        assert_eq!(task.has_failed(), failed);
    });
}
