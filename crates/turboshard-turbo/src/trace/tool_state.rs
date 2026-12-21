//! The directories under the home directory where tools keep their own state.

/// The components, below the home directory, of the directories where tools
/// keep state that no task input depends on: vitest's own state, and the
/// package managers corepack installs at the version `package.json` pins.
const TOOL_STATE_DIRECTORIES: [&[&str]; 2] = [
    &[".local", "share", "vitest"],
    &[".cache", "node", "corepack"],
];

/// # Tool State
///
/// The components of the directories that hold tool state, or none when there
/// is no home directory.
#[derive(Debug, Clone, Default)]
pub(super) struct ToolState(Vec<Vec<String>>);

impl ToolState {
    /// The tool state under the home directory whose components are `home`.
    pub(super) fn under_home(home: &[&str]) -> Self {
        Self(
            TOOL_STATE_DIRECTORIES
                .iter()
                .map(|below| {
                    home.iter()
                        .chain(below.iter())
                        .map(|part| (*part).to_owned())
                        .collect()
                })
                .collect(),
        )
    }

    /// Whether the path with components `parts` lies in one of the
    /// directories.
    pub(super) fn contains(&self, parts: &[&str]) -> bool {
        self.0.iter().any(|directory| {
            parts.len() >= directory.len()
                && parts
                    .iter()
                    .zip(directory)
                    .all(|(part, state)| part == state)
        })
    }
}

/// Whether the path with components `parts` lies in a tool's state directory
/// under any home, so a trace recorded before its home's state was dropped
/// still matches.
pub(super) fn is_in_tool_state(parts: &[&str]) -> bool {
    TOOL_STATE_DIRECTORIES.iter().any(|directory| {
        parts
            .windows(directory.len())
            .any(|window| window == *directory)
    })
}
