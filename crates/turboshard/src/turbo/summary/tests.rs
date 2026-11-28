//! Properties of finding and reading a run's summary.

use bolero::check;
use bolero_generator::TypeGenerator;

use super::{Summaries, SummaryError};

/// What turbo left under `.turbo/runs` during the run.
#[derive(Debug, Clone, TypeGenerator)]
enum Left {
    /// No new file.
    Nothing,
    /// A directory where a summary should be.
    Directory,
    /// A file that is not JSON.
    Junk(String),
}

impl Left {
    /// Writes it under `root` and reads the summary back.
    fn read(&self, root: &std::path::Path) -> Result<(), SummaryError> {
        let before = Summaries::list(root)?;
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
        Summaries::list(root)?.newest_since(&before).map(|_| ())
    }
}

#[test]
fn a_summary_that_is_missing_unreadable_or_not_json_says_which() {
    check!().with_type::<Left>().for_each(|left| {
        let dir = tempfile::tempdir().ok();
        let root = dir.as_ref().map(tempfile::TempDir::path);
        let outcome = root.map(|root| left.read(root));
        let matched = matches!(
            (left, outcome),
            (Left::Nothing, Some(Err(SummaryError::Missing)))
                | (Left::Directory, Some(Err(SummaryError::Io(_))))
                | (Left::Junk(_), Some(Err(SummaryError::Parse(_)))),
        );
        assert!(matched, "{left:?}");
    });
}
