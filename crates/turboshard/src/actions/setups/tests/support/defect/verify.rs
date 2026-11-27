//! Checking a defect's setups against the static checks.

use std::io;

use super::Defect;
use crate::actions::setups::SetupPlan;
use crate::actions::setups::tests::support::repo::Repo;

impl Defect {
    /// Accepts a valid setup; else every problem is the defect's.
    pub(in super::super::super) fn verify(self) -> io::Result<()> {
        let repo = Repo::new()?;
        let checked = SetupPlan::check(self.setups(&repo)?, &repo.work());
        match (self, checked) {
            (Self::Valid, Ok(_)) => Ok(()),
            (Self::Valid, Err(errors)) => Err(io::Error::other(format!(
                "rejected a valid setup: {errors}"
            ))),
            (_, Ok(_)) => Err(io::Error::other(format!("accepted {self:?}"))),
            (_, Err(errors)) => {
                assert!(!errors.0.is_empty());
                for error in &errors.0 {
                    assert!(self.explains(&error.problem), "{self:?}: {error}");
                    assert!(
                        error
                            .to_string()
                            .contains(&error.capability.to_string())
                    );
                }
                Ok(())
            }
        }
    }
}
