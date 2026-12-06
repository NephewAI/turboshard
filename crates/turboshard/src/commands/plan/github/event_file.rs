//! The event's payload, as far as the plan reads it.

use std::path::Path;

use serde_json::Value;

/// The event's payload, read for the default branch and the base commit.
#[derive(Debug, Clone, Default)]
pub(in crate::commands::plan) struct EventFile(Value);

impl EventFile {
    /// Reads the event file; a missing or odd one says nothing.
    pub(in crate::commands::plan) fn read_event_file(
        path: Option<&Path>,
    ) -> Self {
        let text = path.and_then(|path| std::fs::read_to_string(path).ok());
        text.and_then(|text| serde_json::from_str(&text).ok())
            .map(Self)
            .unwrap_or_default()
    }

    /// The text at `pointer` in the payload.
    fn find_text(&self, pointer: &str) -> Option<String> {
        let found = self.0.pointer(pointer);
        found.and_then(Value::as_str).map(str::to_owned)
    }

    /// The default branch, `main` when the event doesn't say.
    pub(in crate::commands::plan) fn default_branch(&self) -> String {
        self.find_text("/repository/default_branch")
            .unwrap_or_else(|| "main".to_owned())
    }

    /// The commit a pull request or queue entry is based on.
    pub(in crate::commands::plan) fn base_commit(&self) -> Option<String> {
        self.find_text("/pull_request/base/sha")
            .or_else(|| self.find_text("/merge_group/base_sha"))
    }
}
