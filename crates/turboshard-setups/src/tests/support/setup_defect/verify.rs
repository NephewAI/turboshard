//! Checking a defect's setups against the static checks.

use std::io;

use super::SetupDefect;
use crate::tests::support::test_repo::TestRepo;
use crate::{CheckErrors, SetupPlan};

impl SetupDefect {
    /// Accepts a valid setup; else every problem is the defect's.
    pub(in super::super::super) fn verify_defect_is_reported(
        self,
    ) -> io::Result<()> {
        let repo = TestRepo::new()?;
        let checked = SetupPlan::check_setups(
            self.write_setup_recipes(&repo)?,
            &repo.work_dir(),
        );
        match (self, checked) {
            (Self::Valid, Ok(_)) => Ok(()),
            (Self::Valid, Err(errors)) => Err(io::Error::other(format!(
                "rejected a valid setup: {errors}"
            ))),
            (_, Ok(_)) => Err(io::Error::other(format!("accepted {self:?}"))),
            (_, Err(errors)) => {
                self.assert_errors_name_defect(&errors);
                Ok(())
            }
        }
    }

    /// Every error is the defect's, named, advised and printed in turn.
    fn assert_errors_name_defect(self, errors: &CheckErrors) {
        assert!(!errors.0.is_empty());
        let lines: Vec<String> =
            errors.0.iter().map(ToString::to_string).collect();
        assert_eq!(errors.to_string(), lines.join("\n"));
        for error in &errors.0 {
            let said = error.suggested_change();
            match self.suggests_text() {
                Some(advice) => assert!(
                    said.is_some_and(|text| text.contains(advice)),
                    "{self:?}: {error}"
                ),
                None => assert!(said.is_none(), "{self:?}: {error}"),
            }
            assert!(self.explains_problem(&error.problem), "{self:?}: {error}");
            let text = error.to_string();
            assert!(
                self.names_in_messages()
                    .is_none_or(|said| text.contains(said))
            );
            assert!(
                self.names_step().map_or_else(
                    || !text.contains(", step"),
                    |step| text.contains(step),
                ),
                "{self:?}: {error}"
            );
            let name = error.capability.to_string();
            assert!(error.to_string().contains(&name));
        }
    }
}
