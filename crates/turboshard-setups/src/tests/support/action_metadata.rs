//! This module holds an action directory whose metadata file has arbitrary
//! bytes.

use std::io;

use crate::InvalidSetupError;
use crate::runner::dir::ActionDir;

/// An action directory whose metadata file holds these bytes.
pub(in super::super) struct ActionMetadata<'a>(pub(in super::super) &'a [u8]);

impl ActionMetadata<'_> {
    /// Reads the directory and returns the error that describes what is wrong
    /// with the bytes.
    pub(in super::super) fn check_action_directory(
        &self,
        yaml: bool,
    ) -> io::Result<()> {
        let dir = tempfile::tempdir()?;
        let name = if yaml { "action.yaml" } else { "action.yml" };
        let file = dir.path().join(name);
        std::fs::write(&file, self.0)?;
        let shown = file.display().to_string();
        let text = std::str::from_utf8(self.0);
        let right =
            match (text.is_ok(), ActionDir::read_action_file(dir.path())) {
                (
                    false,
                    Err(error @ InvalidSetupError::ActionUnreadable { .. }),
                )
                | (
                    true,
                    Err(error @ InvalidSetupError::ActionInvalid { .. }),
                ) => error.to_string().contains(&shown),
                (true, Ok(found)) => found.dir == dir.path(),
                _ => false,
            };
        assert!(right);
        let missing = ActionDir::read_action_file(&dir.path().join("none"));
        assert!(matches!(
            missing,
            Err(InvalidSetupError::ActionMissing { .. })
        ));
        Ok(())
    }
}
