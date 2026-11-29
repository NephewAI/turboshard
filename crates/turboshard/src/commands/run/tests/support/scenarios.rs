//! The properties' cases, one run each.

use super::hosted::Hosting;
use super::{
    CaseError, Checkout, Edit, GeneratedRepo, Need, Place, ShardEnded, Written,
};
use crate::commands::tests::support::mock::MockCase;
use turboshard_plan::CapFlag;

/// The cases of `run`'s properties.
pub(crate) struct Scenarios<'a>(pub(crate) &'a GeneratedRepo);

impl Scenarios<'_> {
    /// Edits the checkout after planning; an input fails the shard.
    pub(crate) fn drift(&self, edit: Edit) -> Result<(), CaseError> {
        let repo = self.0.passing().needing(|_| Need::Nothing);
        let written = repo.write(MockCase::open_mock_case())?;
        let entry = written.entry(&[])?;
        let checkout = Checkout::of(&written)?;
        checkout.edit(edit, repo.packages.len())?;
        match checkout.run(&written, &entry)? {
            Err(failure) => {
                assert_eq!(edit.place, Place::Input, "{failure:?}");
            }
            Ok(()) => assert_eq!(edit.place, Place::Outside),
        }
        Ok(())
    }

    /// Runs with a failing setup on; only the tasks that need it fail.
    pub(crate) fn setups(&self) -> Result<(), CaseError> {
        let repo = self.0.passing();
        let case = MockCase::open_mock_case();
        let written: Written = repo.write(case)?;
        let entry =
            written.entry(&[("boom", CapFlag::On), ("fine", CapFlag::On)])?;
        let checkout = Checkout::of(&written)?;
        let ran = checkout.run(&written, &entry)?;
        let expected = repo.expected_failures(&written);
        let listed = Hosting(case).stored(&checkout, &entry)?;
        assert_eq!(listed.unwrap_or_default(), expected);
        assert!(!ShardEnded::passed(ran)?);
        Ok(())
    }
}
