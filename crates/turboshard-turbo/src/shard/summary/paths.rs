//! Lists the run summary files under `.turbo/runs` and reads the newest new
//! one.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use super::run::RunSummary;
use crate::TurboError;

/// # Run Summary Paths
///
/// The set of run summary files that exist under `.turbo/runs`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SummaryPaths(BTreeSet<PathBuf>);

impl SummaryPaths {
    /// # List Summary Paths
    ///
    /// Lists the summary files under `root`; the set is empty when the
    /// directory does not exist.
    pub fn list_summary_paths(root: &Path) -> Result<Self, TurboError> {
        let directory = root.join(".turbo").join("runs");
        let Ok(entries) = std::fs::read_dir(&directory) else {
            return Ok(Self(BTreeSet::new()));
        };
        let paths = entries
            .map(|entry| entry.map(|entry| entry.path()))
            .collect::<Result<_, _>>()?;
        Ok(Self(paths))
    }

    /// # Read Newest Summary
    ///
    /// Reads the newest summary that is not in `before`, and fails when there
    /// is none or it is not valid JSON.
    pub fn read_newest_since(
        &self,
        before: &Self,
    ) -> Result<RunSummary, TurboError> {
        let path = self
            .0
            .difference(&before.0)
            .last()
            .ok_or(TurboError::SummaryMissing)?;
        let text = std::fs::read_to_string(path)?;
        Ok(serde_json::from_str(&text)?)
    }
}
