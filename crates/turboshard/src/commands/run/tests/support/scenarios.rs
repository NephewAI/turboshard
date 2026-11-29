//! The properties' cases, one run each.

use std::collections::BTreeSet;

use turboshard_plan::CapFlag;

use super::{
    CaseError, Checkout, Edit, GeneratedRepo, Need, Place, ShardEnded, Written,
};
use crate::commands::tests::support::mock::Case;

/// The cases of `run`'s properties.
pub(crate) struct Scenarios<'a>(pub(crate) &'a GeneratedRepo);

impl Scenarios<'_> {
    /// Runs with no setups; the failed file lists the failing scripts.
    pub(crate) fn failures(&self) -> Result<(), CaseError> {
        let repo = self.0.needing(|_| Need::Nothing);
        let written = repo.write(Case::open())?;
        let entry = written.entry(&[])?;
        let checkout = Checkout::of(&written)?;
        let ran = checkout.run(&written, &entry)?;
        let expected = repo.expected_failures(&written);
        let listed = checkout.failed()?;
        assert_eq!(listed.iter().cloned().collect::<BTreeSet<_>>(), expected);
        assert_eq!(listed.len(), expected.len());
        assert_eq!(ShardEnded::passed(ran)?, expected.is_empty());
        Ok(())
    }

    /// Edits the checkout after planning; an input fails the shard.
    pub(crate) fn drift(&self, edit: Edit) -> Result<(), CaseError> {
        let repo = self.0.passing().needing(|_| Need::Nothing);
        let written = repo.write(Case::open())?;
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
        let written: Written = repo.write(Case::open())?;
        let entry =
            written.entry(&[("boom", CapFlag::On), ("fine", CapFlag::On)])?;
        let checkout = Checkout::of(&written)?;
        let ran = checkout.run(&written, &entry)?;
        let expected = repo.expected_failures(&written);
        let listed: BTreeSet<_> = checkout.failed()?.into_iter().collect();
        assert_eq!(listed, expected);
        assert!(!ShardEnded::passed(ran)?);
        Ok(())
    }
}
