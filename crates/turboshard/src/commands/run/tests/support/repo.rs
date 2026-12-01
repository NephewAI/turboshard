//! A generated workspace of a few pnpm packages.

use std::collections::BTreeSet;
use std::sync::atomic::{AtomicUsize, Ordering};

use bolero_generator::{TypeGenerator, produce};
use turboshard_plan::TaskKey;

use super::layout::WorkspaceLayout;
use super::{CaseError, CheckOutcome, PackageSpec, TaskNeed, WrittenWorkspace};
use crate::commands::tests::support::git::GitRunner;
use crate::commands::tests::support::mock::MockCase;

/// How many workspaces this process wrote, which names their packages.
static WRITTEN: AtomicUsize = AtomicUsize::new(0);

/// A generated workspace of a few pnpm packages.
#[derive(Debug, Clone, TypeGenerator)]
pub(crate) struct GeneratedRepo {
    /// The packages.
    #[generator(produce::<Vec<_>>().with().len(1usize..=3))]
    pub(crate) packages: Vec<PackageSpec>,
}

impl GeneratedRepo {
    /// A workspace of one package whose script ends as `check` says.
    pub(crate) fn single_package(check: CheckOutcome) -> Self {
        let package = PackageSpec {
            check,
            need: TaskNeed::Nothing,
        };
        Self {
            packages: vec![package],
        }
    }

    /// Writes the workspace under a new temp dir and commits it.
    pub(crate) fn write_workspace(
        &self,
        case: MockCase,
    ) -> Result<WrittenWorkspace, CaseError> {
        let dir = tempfile::tempdir()?;
        let number = WRITTEN.fetch_add(1, Ordering::Relaxed);
        WorkspaceLayout(self.packages.len()).write_shared_files(dir.path())?;
        self.packages
            .iter()
            .enumerate()
            .try_for_each(|(at, package)| {
                let name = WrittenWorkspace::name_package(number, at);
                package.write_package(dir.path(), at, &name)
            })?;
        GitRunner::init_and_commit(dir.path())?;
        Ok(WrittenWorkspace::new(dir, case, self.clone(), number))
    }

    /// The failing scripts, and the tasks needing a setup the pool lacks.
    pub(crate) fn expected_failures(
        &self,
        written: &WrittenWorkspace,
        boom_provided: bool,
    ) -> BTreeSet<TaskKey> {
        let failing = |package: &PackageSpec| {
            package.check == CheckOutcome::Fail
                || (package.need == TaskNeed::Boom && !boom_provided)
        };
        let packages = self.packages.iter().enumerate();
        packages
            .filter(|(_, package)| failing(package))
            .map(|(at, _)| written.package_task(at))
            .collect()
    }

    /// The same workspace with the given needs.
    pub(crate) fn with_needs(
        &self,
        needs: impl Fn(TaskNeed) -> TaskNeed,
    ) -> Self {
        let each = |package: &PackageSpec| PackageSpec {
            need: needs(package.need),
            ..*package
        };
        Self {
            packages: self.packages.iter().map(each).collect(),
        }
    }

    /// The same workspace with every script passing.
    pub(crate) fn with_passing_scripts(&self) -> Self {
        let each = |package: &PackageSpec| PackageSpec {
            check: CheckOutcome::Pass,
            ..*package
        };
        Self {
            packages: self.packages.iter().map(each).collect(),
        }
    }
}
