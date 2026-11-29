//! A generated workspace of a few pnpm packages.

use std::collections::BTreeSet;
use std::sync::atomic::{AtomicUsize, Ordering};

use bolero_generator::{TypeGenerator, produce};
use turboshard_plan::TaskKey;

use super::layout::Layout;
use super::{CaseError, Check, Need, Package, Written};
use crate::commands::tests::support::git::GitRunner;
use crate::commands::tests::support::mock::MockCase;

/// How many workspaces this process wrote, which names their packages.
static WRITTEN: AtomicUsize = AtomicUsize::new(0);

/// A generated workspace of a few pnpm packages.
#[derive(Debug, Clone, TypeGenerator)]
pub(crate) struct GeneratedRepo {
    /// The packages.
    #[generator(produce::<Vec<_>>().with().len(1usize..=3))]
    pub(crate) packages: Vec<Package>,
}

impl GeneratedRepo {
    /// A workspace of one package whose script ends as `check` says.
    pub(crate) fn one(check: Check) -> Self {
        let package = Package {
            check,
            need: Need::Nothing,
        };
        Self {
            packages: vec![package],
        }
    }

    /// Writes the workspace under a new temp dir and commits it.
    pub(crate) fn write(&self, case: MockCase) -> Result<Written, CaseError> {
        let dir = tempfile::tempdir()?;
        let number = WRITTEN.fetch_add(1, Ordering::Relaxed);
        Layout(self.packages.len()).write(dir.path())?;
        for (at, package) in self.packages.iter().enumerate() {
            let name = Written::package_name(number, at);
            package.write(dir.path(), at, &name)?;
        }
        GitRunner::init_and_commit(dir.path())?;
        Ok(Written::new(dir, case, self.clone(), number))
    }

    /// The failing scripts, and the tasks that need the failing setup.
    pub(crate) fn expected_failures(
        &self,
        written: &Written,
    ) -> BTreeSet<TaskKey> {
        let failing = |package: &Package| {
            package.check == Check::Fail || package.need == Need::Boom
        };
        let packages = self.packages.iter().enumerate();
        packages
            .filter(|(_, package)| failing(package))
            .map(|(at, _)| written.task(at))
            .collect()
    }

    /// The same workspace with the given needs.
    pub(crate) fn needing(&self, needs: impl Fn(Need) -> Need) -> Self {
        let each = |package: &Package| Package {
            need: needs(package.need),
            ..*package
        };
        Self {
            packages: self.packages.iter().map(each).collect(),
        }
    }

    /// The same workspace with every script passing.
    pub(crate) fn passing(&self) -> Self {
        let each = |package: &Package| Package {
            check: Check::Pass,
            ..*package
        };
        Self {
            packages: self.packages.iter().map(each).collect(),
        }
    }
}
