//! Normalises the paths a task touches and sorts each into the repository, a
//! `node_modules` resolution, or outside the repository.

use serde::{Deserialize, Serialize};

/// The path component that stays in place.
const CURRENT_DIRECTORY: &str = ".";
/// The path component that steps up.
const PARENT_DIRECTORY: &str = "..";
/// The directory that holds an installed package's files.
const MODULES_DIRECTORY: &str = "node_modules";
/// The directory of pnpm's virtual store, inside `node_modules`.
const PNPM_STORE: &str = ".pnpm";

/// # Package Version
///
/// The installed version of a package, as pnpm's store names it, without the
/// suffix that lists the peers it was installed with.
#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Serialize,
    Deserialize,
    bolero_generator::TypeGenerator,
)]
#[serde(transparent)]
pub struct PackageVersion(pub String);

/// # Package Resolution
///
/// One installed package version that a task's reads resolved to, found from a
/// path of the form `node_modules/.pnpm/<name>@<version>.../node_modules/<name>/`.
/// It stands for every file, probe and listing below that directory.
///
/// # Examples
///
/// ```
/// use turboshard_turbo::PackageResolution;
///
/// let json = r#"{"name":"@types/node","version":"20.1.0"}"#;
/// let resolution: PackageResolution = serde_json::from_str(json).unwrap();
/// assert_eq!(resolution.name, "@types/node");
/// ```
#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Serialize,
    Deserialize,
    bolero_generator::TypeGenerator,
)]
pub struct PackageResolution {
    /// The package name, with its scope when it has one.
    pub name: String,
    /// The installed version, without pnpm's peer-dependency suffix.
    pub version: PackageVersion,
}

/// A path inside the repository, relative to its root and `/`-separated.
#[derive(
    Debug, Clone, PartialEq, Eq, PartialOrd, Ord, bolero_generator::TypeGenerator,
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
}

impl PathClassifier {
    /// Creates the classifier of the repository at the absolute path `root`.
    pub(crate) fn new(root: &str) -> Self {
        Self {
            root: normalise_components(root)
                .into_iter()
                .map(str::to_owned)
                .collect(),
        }
    }

    /// Sorts the absolute path `absolute`, after resolving its `.`, `..` and
    /// repeated `/` lexically.
    pub(crate) fn classify_path(&self, absolute: &str) -> PathClass {
        let parts = normalise_components(absolute);
        self.strip_root(&parts).map_or_else(
            || PathClass::Outside(format!("/{}", parts.join("/"))),
            classify_inside,
        )
    }

    /// Returns the components below the root, or `None` when `parts` lies
    /// outside it.
    fn strip_root<'a>(&self, parts: &'a [&'a str]) -> Option<&'a [&'a str]> {
        let inside = parts
            .iter()
            .zip(&self.root)
            .all(|(part, root)| *part == root.as_str());
        parts
            .get(self.root.len()..)
            .filter(|_| inside)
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
                read_resolution(below)
                    .map_or(PathClass::Dropped, PathClass::Resolution)
            },
        )
}

/// Reads the package from the components below a `node_modules` directory, when
/// they run through pnpm's store.
fn read_resolution(below: &[&str]) -> Option<PackageResolution> {
    let (store, rest) = below.split_first()?;
    let (id, rest) = rest.split_first()?;
    let (modules, package) = rest.split_first()?;
    (*store == PNPM_STORE && *modules == MODULES_DIRECTORY).then_some(())?;
    Some(PackageResolution {
        name: read_package_name(package)?,
        version: read_store_version(id)?,
    })
}

/// Reads the package name from the components under the store's inner
/// `node_modules`, which take two for a scoped package.
fn read_package_name(package: &[&str]) -> Option<String> {
    let (first, rest) = package.split_first()?;
    if first.starts_with('@') {
        rest.first().map(|second| format!("{first}/{second}"))
    } else {
        Some((*first).to_owned())
    }
}

/// Reads the version from a store directory such as `@types+node@20.1.0` or
/// `react-dom@18.2.0_react@18.2.0`, which ends at pnpm's peer suffix.
fn read_store_version(id: &str) -> Option<PackageVersion> {
    let (_, version) = id.strip_prefix('@').unwrap_or(id).split_once('@')?;
    version
        .split(['_', '('])
        .next()
        .filter(|version| !version.is_empty())
        .map(|version| PackageVersion(version.to_owned()))
}

#[cfg(test)]
mod paths_tests;
