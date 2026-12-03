//! Where the tasks' `PATH` starts.

use crate::readiness::SetupExports;

/// What separates directories in `PATH`.
#[cfg(windows)]
const SEPARATOR: &str = ";";

/// What separates directories in `PATH`.
#[cfg(not(windows))]
const SEPARATOR: &str = ":";

/// Where the tasks' `PATH` starts, which only the environment knows.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BasePath(pub Option<String>);

impl BasePath {
    /// The `PATH` entry with the exported directories first, when any were.
    pub(super) fn render_path_entry(
        &self,
        exports: &SetupExports,
    ) -> Option<(String, String)> {
        if exports.path.is_empty() {
            return None;
        }
        let first = exports.path.iter().map(|dir| dir.display().to_string());
        let rest = self.0.iter().map(ToString::to_string);
        let joined: Vec<String> = first.chain(rest).collect();
        let name = String::from("PATH");
        Some((name, joined.join(SEPARATOR)))
    }
}
