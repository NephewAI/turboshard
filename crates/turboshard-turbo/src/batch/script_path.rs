//! The `PATH` directories that a package manager puts in front of a package
//! script, which batch commands and tails get too.

use std::env::{join_paths, split_paths};
use std::path::{Path, PathBuf};

use turborepo_repository::package_manager::PackageManager;

/// The directory of a package's installed executables.
const BIN_DIR: &str = "node_modules/.bin";

/// The environment variable that lists where to find executables.
const PATH_NAME: &str = "PATH";

/// Which directories above a package a package manager searches.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BinSearch {
    /// The package's own directory, then the workspace root.
    PackageAndRoot,
    /// The package's directory and every one above it, up to the root.
    EveryAncestor,
}

impl BinSearch {
    /// Gives the search of `manager`: npm and bun walk up every ancestor, pnpm
    /// and yarn take the package and the workspace root, and an unknown
    /// manager gets the same as them.
    fn from_manager(manager: Option<&PackageManager>) -> Self {
        match manager {
            Some(PackageManager::Npm | PackageManager::Bun) => {
                Self::EveryAncestor
            }
            _ => Self::PackageAndRoot,
        }
    }
}

/// # Script Path
///
/// The executable directories that the workspace's package manager adds to
/// `PATH` for a package script, so that a command run outside the package
/// manager finds the same tools.
#[derive(Debug, Clone)]
pub(crate) struct ScriptPath {
    /// The repository root.
    root: PathBuf,
    /// Which directories the package manager searches.
    search: BinSearch,
}

impl ScriptPath {
    /// Creates the path rule of the workspace at `root` whose package manager
    /// is `manager`, if turbo knows it.
    pub(crate) fn new(root: PathBuf, manager: Option<&PackageManager>) -> Self {
        Self {
            root,
            search: BinSearch::from_manager(manager),
        }
    }

    /// Gives the repository root.
    pub(crate) fn root(&self) -> &Path {
        &self.root
    }

    /// Lists the executable directories for a script that runs in the package
    /// directory `package_dir` under the root, nearest first; only the root's
    /// when there is none.
    pub(crate) fn list_bin_dirs(
        &self,
        package_dir: Option<&str>,
    ) -> Vec<PathBuf> {
        let nearest = package_dir.map(Path::new);
        let mut levels: Vec<&Path> = match (self.search, nearest) {
            (BinSearch::EveryAncestor, Some(dir)) => dir.ancestors().collect(),
            (BinSearch::PackageAndRoot, Some(dir)) => {
                vec![dir, Path::new("")]
            }
            (_, None) => vec![Path::new("")],
        };
        levels.dedup();
        let bin = |level: &Path| self.root.join(level).join(BIN_DIR);
        levels.into_iter().map(bin).collect()
    }

    /// Renders a `PATH` value with the executable directories of
    /// `package_dir` in front of `inherited`; `None` when it cannot be joined.
    pub(crate) fn render_path(
        &self,
        package_dir: Option<&str>,
        inherited: Option<&str>,
    ) -> Option<String> {
        let rest = inherited.into_iter().flat_map(split_paths);
        let dirs = self.list_bin_dirs(package_dir).into_iter().chain(rest);
        let joined = join_paths(dirs).ok()?;
        Some(joined.to_string_lossy().into_owned())
    }

    /// Gives `env` with its `PATH`, the last one set, extended by the root's
    /// executable directory, for a command that runs at the root.
    pub(crate) fn extend_environment(
        &self,
        env: Vec<(String, String)>,
    ) -> Vec<(String, String)> {
        let inherited = env
            .iter()
            .rev()
            .find(|(name, _)| name == PATH_NAME)
            .map(|(_, value)| value.as_str());
        let path = self.render_path(None, inherited);
        let path = path.map(|value| (PATH_NAME.to_owned(), value));
        env.into_iter().chain(path).collect()
    }
}
