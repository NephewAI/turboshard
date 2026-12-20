//! Normalises the paths a task touches and sorts each into the repository, a
//! `node_modules` resolution, or outside the repository.

use super::resolution::{MODULES_DIRECTORY, PackageResolution};
use super::tool_state::ToolState;

/// The path component that stays in place.
const CURRENT_DIRECTORY: &str = ".";
/// The path component that steps up.
const PARENT_DIRECTORY: &str = "..";

/// A path inside the repository, relative to its root and `/`-separated.
#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    bolero_generator::TypeGenerator,
)]
pub(crate) struct RepoPath(pub(crate) String);

impl AsRef<std::path::Path> for RepoPath {
    fn as_ref(&self) -> &std::path::Path {
        std::path::Path::new(&self.0)
    }
}

/// Where a touched path lies.
#[derive(Debug, Clone, PartialEq, Eq, bolero_generator::TypeGenerator)]
pub(crate) enum PathClass {
    /// A path inside the repository, outside `node_modules`, relative to the
    /// repository root and `/`-separated.
    Repository(RepoPath),
    /// A file of an installed package, which stands for the package.
    Resolution(PackageResolution),
    /// Some other path inside a `node_modules` directory, which is dropped.
    Dropped,
    /// A path outside the repository, as a normalised absolute path.
    Outside(String),
}

/// Sorts absolute paths against one repository root.
#[derive(Debug, Clone)]
pub(crate) struct PathClassifier {
    /// The components of the repository root.
    root: Vec<String>,
    /// The components of the directory that holds tool state under the home
    /// directory, or none when there is no home.
    tool_state: ToolState,
}

impl PathClassifier {
    /// Creates the classifier of the repository at the absolute path `root`.
    pub(crate) fn new(root: &str) -> Self {
        Self {
            root: normalise_components(root)
                .into_iter()
                .map(str::to_owned)
                .collect(),
            tool_state: ToolState::default(),
        }
    }

    /// Drops the paths under the tool-state directory of the home directory
    /// `home`, which is the recording environment's; none drops nothing.
    pub(crate) fn with_home(mut self, home: Option<&str>) -> Self {
        self.tool_state = home
            .map(|home| ToolState::under_home(&normalise_components(home)))
            .unwrap_or_default();
        self
    }

    /// Sorts the absolute path `absolute`, after resolving its `.`, `..` and
    /// repeated `/` lexically.
    pub(crate) fn classify_path(&self, absolute: &str) -> PathClass {
        let parts = normalise_components(absolute);
        if self.tool_state.contains(&parts) {
            PathClass::Dropped
        } else {
            self.strip_root(&parts).map_or_else(
                || PathClass::Outside(format!("/{}", parts.join("/"))),
                classify_inside,
            )
        }
    }

    /// Returns the components below the root, or `None` when `parts` lies
    /// outside it.
    fn strip_root<'a>(&self, parts: &'a [&'a str]) -> Option<&'a [&'a str]> {
        let inside = parts
            .iter()
            .zip(&self.root)
            .all(|(part, root)| *part == root.as_str());
        parts.get(self.root.len()..).filter(|_| inside)
    }
}

/// Splits `text` into its components, resolving `.`, `..` and empty parts.
fn normalise_components(text: &str) -> Vec<&str> {
    text.split('/')
        .filter(|part| !part.is_empty() && *part != CURRENT_DIRECTORY)
        .fold(Vec::new(), |mut parts, part| {
            if part == PARENT_DIRECTORY {
                parts.pop();
            } else {
                parts.push(part);
            }
            parts
        })
}

/// Sorts the path whose components below the repository root are `parts`.
fn classify_inside(parts: &[&str]) -> PathClass {
    parts
        .iter()
        .position(|part| *part == MODULES_DIRECTORY)
        .and_then(|at| parts.get(at.saturating_add(1)..))
        .map_or_else(
            || PathClass::Repository(RepoPath(parts.join("/"))),
            |below| {
                PackageResolution::read_below_modules(below)
                    .map_or(PathClass::Dropped, PathClass::Resolution)
            },
        )
}

#[cfg(test)]
mod paths_tests;
