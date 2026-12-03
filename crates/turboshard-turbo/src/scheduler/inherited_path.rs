//! The `PATH` a shard inherited from its environment.

use crate::readiness::SetupExports;

/// What separates directories in `PATH`.
#[cfg(windows)]
const PATH_SEPARATOR: &str = ";";

/// What separates directories in `PATH`.
#[cfg(not(windows))]
const PATH_SEPARATOR: &str = ":";

/// The `PATH` the shard process started with; exported directories go first.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InheritedPath(pub Option<String>);

impl InheritedPath {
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
        Some((name, joined.join(PATH_SEPARATOR)))
    }
}
