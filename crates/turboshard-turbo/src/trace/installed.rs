//! What the lockfile installs for each package, found once per package and
//! once per directory, so the root's installs that every package shares are
//! read once.

use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use turboshard_plan::{PackageName, WorkspaceLayout};

use super::head::HeadView;
use super::lock::LockClosures;
use super::paths::RepoPath;
use super::resolution::PackageResolution;
use super::stored::StoredTrace;

/// A set of package versions the lockfile installs, shared between packages.
pub(super) type SharedInstalls = Rc<BTreeSet<PackageResolution>>;

/// The package versions a lockfile installs, or `None` without a lockfile or
/// when nothing needs them.
#[derive(Debug, Clone)]
pub(super) struct InstalledPackages(pub(super) Option<SharedInstalls>);

/// Where installs are read from: the lockfile, the commit and its packages.
pub(super) struct InstallSource<'a, Head: HeadView> {
    /// The parsed lockfile, or `None` when the commit has none.
    pub(super) lock: Option<&'a LockClosures>,
    /// The commit whose manifests the lockfile is read against.
    pub(super) head: &'a Head,
    /// The packages and their directories.
    pub(super) layout: &'a WorkspaceLayout,
}

/// The installs found so far, by package and by directory.
#[derive(Debug, Default)]
pub(super) struct InstalledByPackage {
    /// Each package's installs, with those of its dependencies and the root.
    packages: BTreeMap<PackageName, InstalledPackages>,
    /// Each directory's installs.
    directories: BTreeMap<RepoPath, SharedInstalls>,
}

impl InstalledByPackage {
    /// Finds what the lockfile installs for the package, the packages it
    /// depends on and the repository root. A package with no `candidates` to
    /// check needs none, and gets `None`.
    pub(super) fn find_for<Head: HeadView>(
        &mut self,
        source: &InstallSource<'_, Head>,
        package: &PackageName,
        candidates: &[StoredTrace],
    ) -> InstalledPackages {
        if candidates.is_empty() {
            InstalledPackages(None)
        } else {
            let cached = self.packages.get(package).cloned();
            cached.unwrap_or_else(|| self.close_package(source, package))
        }
    }

    /// Unions the installs of the package's directories and the root's, and
    /// keeps the result for the package.
    fn close_package<Head: HeadView>(
        &mut self,
        source: &InstallSource<'_, Head>,
        package: &PackageName,
    ) -> InstalledPackages {
        let found = InstalledPackages(source.lock.map(|lock| {
            // The root's installs, such as test tools, reach every package.
            let dirs = source.layout.list_closure_dirs(package);
            let sets: Vec<SharedInstalls> = dirs
                .into_iter()
                .chain([""])
                .map(|dir| self.find_in_directory(source.head, lock, dir))
                .collect();
            Rc::new(sets.iter().flat_map(|set| set.iter().cloned()).collect())
        }));
        self.packages.insert(package.clone(), found.clone());
        found
    }

    /// Finds what the lockfile installs for one directory, once per directory.
    fn find_in_directory<Head: HeadView>(
        &mut self,
        head: &Head,
        lock: &LockClosures,
        directory: &str,
    ) -> SharedInstalls {
        self.directories
            .entry(RepoPath(directory.to_owned()))
            .or_insert_with(|| Rc::new(lock.find_installed(head, &[directory])))
            .clone()
    }
}
