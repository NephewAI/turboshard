//! Checking a defect's setups against the static checks.

use std::io;

use super::Defect;
use crate::actions::setups::tests::support::repo::Repo;
use crate::actions::setups::{CheckErrors, SetupPlan};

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
                self.accept(&errors);
                Ok(())
            }
        }
    }

    /// Every error is the defect's, named, advised and printed in turn.
    fn accept(self, errors: &CheckErrors) {
        assert!(!errors.0.is_empty());
        let lines: Vec<String> =
            errors.0.iter().map(ToString::to_string).collect();
        assert_eq!(errors.to_string(), lines.join("\n"));
        for error in &errors.0 {
            let said = error.suggestion().map(|s| s.to_string());
            match self.advice() {
                Some(advice) => assert!(
                    said.is_some_and(|text| text.contains(advice)),
                    "{self:?}: {error}"
                ),
                None => assert!(said.is_none(), "{self:?}: {error}"),
            }
            assert!(self.explains(&error.problem), "{self:?}: {error}");
            let text = error.to_string();
            assert!(self.says().is_none_or(|said| text.contains(said)));
            let name = error.capability.to_string();
            assert!(error.to_string().contains(&name));
        }
    }
}
