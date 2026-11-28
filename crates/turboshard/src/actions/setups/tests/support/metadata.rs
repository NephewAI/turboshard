//! An action directory holding whatever bytes an `action.yml` may.

use std::io;

use crate::actions::setups::ActionError;
use crate::actions::setups::action::ActionDir;

/// An action directory whose metadata file is these bytes.
pub(in super::super) struct Metadata<'a>(pub(in super::super) &'a [u8]);

impl Metadata<'_> {
    /// Reads the directory; the error says what is wrong with the bytes.
    pub(in super::super) fn check(&self, yaml: bool) -> io::Result<()> {
        let dir = tempfile::tempdir()?;
        let name = if yaml { "action.yaml" } else { "action.yml" };
        let file = dir.path().join(name);
        std::fs::write(&file, self.0)?;
        let shown = file.display().to_string();
        let text = std::str::from_utf8(self.0);
        let right = match (text.is_ok(), ActionDir::read(dir.path())) {
            (false, Err(error @ ActionError::Unreadable { .. }))
            | (true, Err(error @ ActionError::Invalid { .. })) => {
                error.to_string().contains(&shown)
            }
            (true, Ok(found)) => found.dir == dir.path(),
            _ => false,
        };
        assert!(right);
        let missing = ActionDir::read(&dir.path().join("none"));
        assert!(matches!(missing, Err(ActionError::Missing { .. })));
        Ok(())
    }
}
