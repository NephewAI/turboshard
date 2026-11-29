//! The run summaries under `.turbo/runs`.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use super::error::SummaryError;
use super::task::Summary;

/// The run summaries under `.turbo/runs`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Summaries(BTreeSet<PathBuf>);

impl Summaries {
    /// The summaries now under `root`.
    pub fn list(root: &Path) -> Result<Self, SummaryError> {
        let directory = root.join(".turbo").join("runs");
        let Ok(entries) = std::fs::read_dir(&directory) else {
            return Ok(Self(BTreeSet::new()));
        };
        let mut found = BTreeSet::new();
        for entry in entries {
            let entry = entry.map_err(SummaryError::io)?;
            found.insert(entry.path());
        }
        Ok(Self(found))
    }

    /// The newest summary that is not in `before`.
    pub fn newest_since(&self, before: &Self) -> Result<Summary, SummaryError> {
        let path = self
            .0
            .difference(&before.0)
            .last()
            .ok_or(SummaryError::Missing)?;
        let text = std::fs::read_to_string(path).map_err(SummaryError::io)?;
        serde_json::from_str(&text).map_err(SummaryError::parse)
    }
}
