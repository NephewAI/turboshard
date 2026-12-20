//! The directory under the home directory where a tool keeps its own state.

/// The components, below the home directory, of the directory where vitest
/// keeps its state, which no task input depends on.
const TOOL_STATE_DIRECTORY: [&str; 3] = [".local", "share", "vitest"];

/// # Tool State
///
/// The components of the directory that holds tool state, or none when there
/// is no home directory.
#[derive(Debug, Clone, Default)]
pub(super) struct ToolState(Vec<String>);

impl ToolState {
    /// The tool state under the home directory whose components are `home`.
    pub(super) fn under_home(home: &[&str]) -> Self {
        Self(
            home.iter()
                .copied()
                .chain(TOOL_STATE_DIRECTORY)
                .map(str::to_owned)
                .collect(),
        )
    }

    /// Whether the path with components `parts` lies in the directory.
    pub(super) fn contains(&self, parts: &[&str]) -> bool {
        !self.0.is_empty()
            && parts
                .iter()
                .zip(&self.0)
                .filter(|(part, state)| *part == state)
                .count()
                == self.0.len()
    }
}
