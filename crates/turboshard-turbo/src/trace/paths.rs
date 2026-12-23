//! Normalises the paths a task touches and sorts each into the repository, a
//! `node_modules` resolution, or outside the repository.

use super::ignored::GIT_DIRECTORY;
use super::lookup::{LinkLookup, classify_modules};
pub(crate) use super::repo_path::RepoPath;
use super::repo_root::RepoRoot;
use super::resolution::{MODULES_DIRECTORY, PackageResolution};
use super::system_paths::SystemPaths;

/// The path component that stays in place.
const CURRENT_DIRECTORY: &str = ".";
/// The path component that steps up.
const PARENT_DIRECTORY: &str = "..";

/// What opens the name of a version of pnpm's store, such as `v10`.
const STORE_VERSION: char = 'v';
/// The directory of a store version that holds its linked packages.
const STORE_LINKS: &str = "links";
/// The store where pnpm keeps the versions of itself that it switches to.
const MANAGER_STORE: &str = "package-manager-store";

/// The entries of git's own directory that say how to read the repository and
/// not what a commit holds.
const GIT_BOOKKEEPING: [&str; 8] = [
    "HEAD",
    "commondir",
    "config",
    "config.worktree",
    "gitdir",
    "index",
    "info",
    "shallow",
];

/// Where a touched path lies.
#[derive(Debug, Clone, PartialEq, Eq, bolero_generator::TypeGenerator)]
pub(crate) enum PathClass {
    /// A path inside the repository, outside `node_modules`, relative to the
    /// repository root and `/`-separated.
    Repository(RepoPath),
    /// A file of an installed package, which stands for the package.
    Resolution(PackageResolution),
    /// A look through one of pnpm's links.
    Link(LinkLookup),
    /// A path no input depends on: any other path inside a `node_modules`
    /// directory, git's bookkeeping, a directory above the repository, or the
    /// system's.
    Dropped,
    /// A path outside the repository that is neither the system's nor a tool's
    /// own, as a normalised absolute path. A package in pnpm's global store is
    /// one, since its path names no version the lockfile can answer for.
    Outside(String),
}

/// Sorts absolute paths against one repository root.
#[derive(Debug, Clone)]
pub(crate) struct PathClassifier {
    /// The repository root.
    root: RepoRoot,
    /// The paths outside the repository that no input depends on.
    system: SystemPaths,
}

impl PathClassifier {
    /// Creates the classifier of the repository at the absolute path `root`.
    pub(crate) fn new(root: &str) -> Self {
        Self {
            root: RepoRoot::from_components(&normalise_components(root)),
            system: SystemPaths::default(),
        }
    }

    /// Takes the paths under the runner's tool cache as the toolchain's; `None`
    /// changes nothing.
    pub(crate) fn with_tool_cache(mut self, tool_cache: Option<&str>) -> Self {
        self.system = tool_cache
            .map(|path| {
                SystemPaths::with_tool_cache(&normalise_components(path))
            })
            .unwrap_or_default();
        self
    }

    /// Sorts the absolute path `absolute`, after resolving its `.`, `..` and
    /// repeated `/` lexically.
    pub(crate) fn classify_path(&self, absolute: &str) -> PathClass {
        let parts = normalise_components(absolute);
        self.root
            .strip_root(&parts)
            .map_or_else(|| self.classify_outside(&parts), classify_inside)
    }

    /// Sorts the path outside the repository whose components are `parts`.
    fn classify_outside(&self, parts: &[&str]) -> PathClass {
        let is_system =
            self.system.holds_path(parts) && !is_shared_store(parts);
        if is_system || self.root.is_held_by(parts) {
            PathClass::Dropped
        } else {
            PathClass::Outside(format!("/{}", parts.join("/")))
        }
    }
}

/// Whether the path runs through a `v<digits>/links` directory of pnpm's
/// store into a `node_modules`. The store of pnpm's own versions is another
/// one: `package.json` pins the version that starts the scripts.
fn is_shared_store(parts: &[&str]) -> bool {
    parts
        .iter()
        .zip(parts.iter().skip(1))
        .any(|(version, links)| {
            let numbered =
                version.strip_prefix(STORE_VERSION).is_some_and(|rest| {
                    !rest.is_empty() && rest.chars().all(|c| c.is_ascii_digit())
                });
            numbered && *links == STORE_LINKS
        })
        && parts.contains(&MODULES_DIRECTORY)
        && !parts.contains(&MANAGER_STORE)
}

/// Splits `text` into its components, resolving `.`, `..` and empty parts.
pub(super) fn normalise_components(text: &str) -> Vec<&str> {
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
    let is_bookkeeping = parts.first() == Some(&GIT_DIRECTORY)
        && parts
            .get(1)
            .is_none_or(|entry| GIT_BOOKKEEPING.contains(entry));
    if is_bookkeeping {
        return PathClass::Dropped;
    }
    parts
        .iter()
        .position(|part| *part == MODULES_DIRECTORY)
        .and_then(|at| parts.split_at_checked(at.saturating_add(1)))
        .map_or_else(
            || PathClass::Repository(RepoPath(parts.join("/"))),
            |(above, below)| classify_modules(above, below),
        )
}

#[cfg(test)]
mod paths_tests;
