//! The paths outside the repository that no task input depends on.

/// The components of the directories that hold the system and the toolchain
/// of GitHub-hosted runners.
const SYSTEM_DIRECTORIES: [&[&str]; 14] = [
    &["opt", "hostedtoolcache"],
    &["run", "current-system"],
    &["run", "wrappers"],
    &["run", "systemd", "resolve"],
    &["usr"],
    &["lib"],
    &["lib64"],
    &["bin"],
    &["sbin"],
    &["etc"],
    &["proc"],
    &["sys"],
    &["dev"],
    &["nix", "store"],
];

/// The components, below any directory, of where tools keep state that no task
/// input depends on: vitest's own state, the package managers corepack
/// installs at the version `package.json` pins, the code Node compiled from
/// files it reads as well, and the user's settings and state of bash, git and
/// the package managers that start the scripts.
const TOOL_STATE: [&[&str]; 10] = [
    &[".local", "share", "vitest"],
    &[".cache", "node", "corepack"],
    &["node-compile-cache"],
    &[".bashrc"],
    &[".gitconfig"],
    &[".config", "git"],
    &[".npmrc"],
    &[".config", "pnpm"],
    &[".local", "share", "pnpm"],
    &[".local", "state", "pnpm"],
];

/// # System Paths
///
/// The directories outside the repository that belong to the system, the
/// toolchain or a tool's own state, on one runner.
#[derive(Debug, Clone, Default)]
pub(super) struct SystemPaths {
    /// The components of the runner's tool cache; empty when it names none.
    tool_cache: Vec<String>,
}

impl SystemPaths {
    /// The system paths of a runner whose tool cache has the components
    /// `parts`.
    pub(super) fn with_tool_cache(parts: &[&str]) -> Self {
        Self {
            tool_cache: parts.iter().map(|part| (*part).to_owned()).collect(),
        }
    }

    /// Whether the path with components `parts` is or lies in one of them.
    pub(super) fn holds_path(&self, parts: &[&str]) -> bool {
        SYSTEM_DIRECTORIES
            .iter()
            .any(|directory| parts.starts_with(directory))
            || TOOL_STATE.iter().any(|directory| {
                parts
                    .windows(directory.len())
                    .any(|window| window == *directory)
            })
            || self.is_in_tool_cache(parts)
    }

    /// Whether the path lies in the runner's tool cache.
    fn is_in_tool_cache(&self, parts: &[&str]) -> bool {
        !self.tool_cache.is_empty()
            && parts.len() >= self.tool_cache.len()
            && parts
                .iter()
                .zip(&self.tool_cache)
                .all(|(part, cache)| *part == cache)
    }
}
