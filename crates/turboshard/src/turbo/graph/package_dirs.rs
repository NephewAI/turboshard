//! Where each package of the run lives.

use std::collections::BTreeMap;

use turborepo_query_api::QueryRun;
use turborepo_run::Run;
use turboshard_plan::PackageName;

use super::task_key::to_task_key;

text_type!(
    /// A package's directory, relative to the repository root.
    PackageDir
);

/// The directories of the packages that have tasks.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PackageDirs(BTreeMap<PackageName, PackageDir>);

impl PackageDirs {
    /// The directory of `package`, `""` for the root.
    #[must_use]
    pub fn of(&self, package: &PackageName) -> Option<&PackageDir> {
        self.0.get(package)
    }

    /// The directories turbo's package graph holds for the run's packages.
    pub(super) fn read(run: &Run) -> Self {
        let graph = run.pkg_dep_graph();
        run.task_ids()
            .into_iter()
            .filter_map(|id| {
                let key = to_task_key(&id);
                let dir = graph.package_dir(&id.package.as_str().into())?;
                Some((key.package, PackageDir::from(dir.as_str())))
            })
            .collect()
    }
}

impl FromIterator<(PackageName, PackageDir)> for PackageDirs {
    fn from_iter<I: IntoIterator<Item = (PackageName, PackageDir)>>(
        entries: I,
    ) -> Self {
        Self(entries.into_iter().collect())
    }
}
