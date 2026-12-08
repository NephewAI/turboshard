//! Test code that generates a workspace of a few pnpm packages.

use std::collections::BTreeSet;

use bolero_generator::{TypeGenerator, produce};
use turboshard_plan::TaskKey;

use super::{CaseError, CheckOutcome, PackageSpec, TaskNeed, WrittenWorkspace};
use crate::commands::commands_tests::command_cases::git::init_and_commit;
use crate::commands::commands_tests::command_cases::mock::MockCase;
use crate::commands::commands_tests::command_cases::pnpm::PnpmRoot;

/// The config that every workspace carries.
const CONFIG: &str = r"tasks: [check]
pools:
  linux:
    runs-on: ubuntu-latest
    has: [linux]
capabilities:
  boom:
    steps:
      - run: echo BOOM; exit 1
  fine:
    steps:
      - run: echo FINE=1 >> $GITHUB_ENV
cancel-on-failure: [pull_request]
";

/// The `turbo.json` that every workspace shares.
const TURBO_JSON: &str = r#"{
  "tasks": {
    "check": { "inputs": ["src/**", "package.json"], "outputs": ["out/**"] }
  }
}
"#;

/// A generated workspace of a few pnpm packages.
#[derive(Debug, Clone, TypeGenerator)]
pub(crate) struct GeneratedRepo {
    /// The packages of the workspace.
    #[generator(produce::<Vec<_>>().with().len(1usize..=3))]
    pub(crate) packages: Vec<PackageSpec>,
}

impl GeneratedRepo {
    /// Builds a workspace of one package whose script ends as `check` says.
    pub(crate) fn single_package(check: CheckOutcome) -> Self {
        let package = PackageSpec {
            check,
            need: TaskNeed::Nothing,
        };
        Self {
            packages: vec![package],
        }
    }

    /// Writes the workspace under a new temporary directory and commits it.
    pub(crate) fn write_workspace(
        &self,
        case: MockCase,
    ) -> Result<WrittenWorkspace, CaseError> {
        let dir = tempfile::tempdir()?;
        let shared = PnpmRoot {
            turbo_json: TURBO_JSON,
            config: CONFIG,
            packages: self.packages.len(),
        };
        shared.write_shared_files(dir.path())?;
        self.packages
            .iter()
            .enumerate()
            .try_for_each(|(at, package)| {
                let name = case.package_name(at);
                package.write_package(dir.path(), at, &name)
            })?;
        init_and_commit(dir.path())?;
        Ok(WrittenWorkspace::new(dir, case, self.clone()))
    }

    /// Lists the failing scripts and the tasks that need a setup the pool
    /// lacks.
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

    /// Copies the workspace with the given needs.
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

    /// Copies the workspace with every script passing.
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
