//! The test cases of the run command's properties, each running a shard once.

use super::hosted::GitHubRun;
use super::{
    CaseError, EditPlace, FileEdit, GeneratedRepo, TaskNeed, WorkspaceClone,
    WrittenWorkspace, has_shard_passed,
};
use crate::commands::commands_tests::command_cases::mock::MockCase;
use crate::commands::run::shard::ShardVerdict;
use turboshard_plan::{CapFlag, CapName};

/// The cases of the properties of the `run` command.
pub(crate) struct RunScenarios<'a>(pub(crate) &'a GeneratedRepo);

impl RunScenarios<'_> {
    /// Edits the checkout after planning, and an input change fails the shard.
    pub(crate) fn run_after_edit(
        &self,
        edit: FileEdit,
    ) -> Result<(), CaseError> {
        let repo = self
            .0
            .with_passing_scripts()
            .with_needs(|_| TaskNeed::Nothing);
        let written = repo.write_workspace(MockCase::open_mock_case())?;
        let entry = written.shard_entry(&[])?;
        let checkout = WorkspaceClone::from_written(&written)?;
        checkout.apply_edit(edit, repo.packages.len())?;
        match checkout.run_entry(&written, &entry)? {
            Err(failure) => {
                assert_eq!(edit.place, EditPlace::Input, "{failure:?}");
            }
            Ok(verdict) => {
                assert_eq!(verdict, ShardVerdict::Passed);
                assert_eq!(edit.place, EditPlace::Outside);
            }
        }
        Ok(())
    }

    /// Runs with a failing setup turned on, which the pool may provide.
    pub(crate) fn run_failing_setup(
        &self,
        pool_provides_boom: bool,
    ) -> Result<(), CaseError> {
        let repo = self.0.with_passing_scripts();
        let case = MockCase::open_mock_case();
        let written: WrittenWorkspace = repo.write_workspace(case)?;
        let mut entry = written
            .shard_entry(&[("boom", CapFlag::On), ("fine", CapFlag::On)])?;
        let checkout = WorkspaceClone::from_written(&written)?;
        let provided = pool_provides_boom.then(|| CapName::from("boom"));
        entry.has.extend(provided.map(|name| (name, CapFlag::On)));
        let ran = checkout.run_entry(&written, &entry)?;
        let expected = repo.expected_failures(&written, pool_provides_boom);
        let listed = GitHubRun(case).read_stored_failures(&checkout, &entry)?;
        assert_eq!(listed.unwrap_or_default(), expected);
        assert_eq!(has_shard_passed(ran)?, pool_provides_boom);
        Ok(())
    }
}
