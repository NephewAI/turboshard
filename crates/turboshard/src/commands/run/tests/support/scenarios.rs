//! The properties' cases, one run each.

use super::hosted::GitHubRun;
use super::{
    CaseError, EditPlace, FileEdit, GeneratedRepo, ShardOutcome, TaskNeed,
    WorkspaceClone, WrittenWorkspace,
};
use crate::commands::tests::support::mock::MockCase;
use turboshard_plan::CapFlag;

/// The cases of `run`'s properties.
pub(crate) struct RunScenarios<'a>(pub(crate) &'a GeneratedRepo);

impl RunScenarios<'_> {
    /// Edits the checkout after planning; an input fails the shard.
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
            Ok(()) => assert_eq!(edit.place, EditPlace::Outside),
        }
        Ok(())
    }

    /// Runs with a failing setup on; only the tasks that need it fail.
    pub(crate) fn run_failing_setup(&self) -> Result<(), CaseError> {
        let repo = self.0.with_passing_scripts();
        let case = MockCase::open_mock_case();
        let written: WrittenWorkspace = repo.write_workspace(case)?;
        let entry = written
            .shard_entry(&[("boom", CapFlag::On), ("fine", CapFlag::On)])?;
        let checkout = WorkspaceClone::from_written(&written)?;
        let ran = checkout.run_entry(&written, &entry)?;
        let expected = repo.expected_failures(&written);
        let listed = GitHubRun(case).read_stored_failures(&checkout, &entry)?;
        assert_eq!(listed.unwrap_or_default(), expected);
        assert!(!ShardOutcome::into_passed(ran)?);
        Ok(())
    }
}
