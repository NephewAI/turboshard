//! Properties of finding and reading a run's summary and of the task accessors.

use bolero::check;
use bolero_generator::TypeGenerator;

use super::{SummaryPaths, SummaryTask, TaskExitCode};
use crate::TurboError;

/// What turbo left under `.turbo/runs` during the run.
#[derive(Debug, Clone, TypeGenerator)]
enum SummarySource {
    /// No new file appeared.
    Nothing,
    /// A directory appeared where a summary file should be.
    Directory,
    /// A file appeared whose content is not JSON.
    Junk(String),
}

impl SummarySource {
    /// Writes this source under `root` and reads the summary back.
    fn read_summary_back(
        &self,
        root: &std::path::Path,
    ) -> Result<(), TurboError> {
        let before = SummaryPaths::list_summary_paths(root)?;
        let runs = root.join(".turbo").join("runs");
        std::fs::create_dir_all(&runs).ok();
        let path = runs.join("run.json");
        match self {
            Self::Nothing => {}
            Self::Directory => {
                std::fs::create_dir_all(&path).ok();
            }
            Self::Junk(bytes) => {
                let text = format!("x{bytes}");
                std::fs::write(&path, text).ok();
            }
        }
        SummaryPaths::list_summary_paths(root)?
            .read_newest_since(&before)
            .map(|_| ())
    }
}

#[test]
fn a_summary_that_is_missing_unreadable_or_not_json_says_which() {
    check!().with_type::<SummarySource>().for_each(|left| {
        let dir = tempfile::tempdir().ok();
        let root = dir.as_ref().map(tempfile::TempDir::path);
        let outcome = root.map(|root| left.read_summary_back(root));
        let matched = matches!(
            (left, outcome),
            (
                SummarySource::Nothing,
                Some(Err(TurboError::SummaryMissing))
            ) | (SummarySource::Directory, Some(Err(TurboError::Io(_))))
                | (SummarySource::Junk(_), Some(Err(TurboError::Json(_)))),
        );
        assert!(matched, "{left:?}");
    });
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
