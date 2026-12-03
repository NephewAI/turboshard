//! Where each package of the run lives.

use std::collections::BTreeMap;

use turborepo_query_api::QueryRun;
use turborepo_run::Run;
use turboshard_plan::PackageName;

use super::task_key::to_task_key;

/// The directories of the packages that have tasks.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PackageDirs(BTreeMap<PackageName, String>);

impl PackageDirs {
    /// The directory of `package`, `""` for the root.
    #[must_use]
    pub fn package_dir(&self, package: &PackageName) -> Option<&String> {
        self.0.get(package)
    }
}

impl From<&Run> for PackageDirs {
    /// The directories turbo's package graph holds for the run's packages.
    fn from(run: &Run) -> Self {
        let graph = run.pkg_dep_graph();
        run.task_ids()
            .into_iter()
            .filter_map(|id| {
                let key = to_task_key(&id);
                let dir = graph.package_dir(&id.package.as_str().into())?;
                Some((key.package, String::from(dir.as_str())))
            })
            .collect()
    }
}

impl FromIterator<(PackageName, String)> for PackageDirs {
    fn from_iter<I: IntoIterator<Item = (PackageName, String)>>(
        entries: I,
    ) -> Self {
        Self(entries.into_iter().collect())
    }
}
