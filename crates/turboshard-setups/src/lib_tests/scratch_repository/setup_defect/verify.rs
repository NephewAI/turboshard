//! This module checks a defect's setups against the static checks.

use std::io;

use super::SetupDefect;
use crate::lib_tests::scratch_repository::test_repo::TestRepo;
use crate::{CheckErrors, SetupPlan};

impl SetupDefect {
    /// Accepts a valid setup, and otherwise requires that every problem is the
    /// defect's.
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

    /// Asserts that every error is the defect's, naming it and printing it in
    /// turn.
    fn assert_errors_name_defect(self, errors: &CheckErrors) {
        assert!(!errors.0.is_empty());
        let lines: Vec<String> =
            errors.0.iter().map(ToString::to_string).collect();
        assert_eq!(errors.to_string(), lines.join("\n"));
        for error in &errors.0 {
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
