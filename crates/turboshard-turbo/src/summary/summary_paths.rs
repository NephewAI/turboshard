//! The run summaries under `.turbo/runs`.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use super::run_summary::RunSummary;
use super::summary_error::SummaryError;

/// The run summaries under `.turbo/runs`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SummaryPaths(BTreeSet<PathBuf>);

impl SummaryPaths {
    /// The summaries now under `root`.
    pub fn list_summary_paths(root: &Path) -> Result<Self, SummaryError> {
        let directory = root.join(".turbo").join("runs");
        let Ok(entries) = std::fs::read_dir(&directory) else {
            return Ok(Self(BTreeSet::new()));
        };
        entries
            .map(|entry| entry.map(|entry| entry.path()))
            .collect::<Result<_, _>>()
            .map(Self)
            .map_err(SummaryError::from_io)
    }

    /// The newest summary that is not in `before`.
    pub fn read_newest_since(
        &self,
        before: &Self,
    ) -> Result<RunSummary, SummaryError> {
        let path = self
            .0
            .difference(&before.0)
            .last()
            .ok_or(SummaryError::Missing)?;
        let text =
            std::fs::read_to_string(path).map_err(SummaryError::from_io)?;
        serde_json::from_str(&text).map_err(SummaryError::from_parse)
    }
}
