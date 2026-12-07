//! An action's directory and its `action.yml`.

use std::path::{Path, PathBuf};

use github_actions_models::action::Action;

use crate::InvalidSetupError;

/// An action's directory with its metadata.
#[derive(Debug)]
pub(crate) struct ActionDir {
    /// Where the action's files are.
    pub(crate) dir: PathBuf,
    /// Its `action.yml`.
    pub(crate) action: Action,
}

impl ActionDir {
    /// Reads the metadata file of the action in `dir`.
    pub(crate) fn read_action_file(
        dir: &Path,
    ) -> Result<Self, InvalidSetupError> {
        for name in ["action.yml", "action.yaml"] {
            let file = dir.join(name);
            if !file.is_file() {
                continue;
            }
            let text = std::fs::read_to_string(&file).map_err(|error| {
                InvalidSetupError::ActionUnreadable {
                    path: file.display().to_string(),
                    reason: error.to_string(),
                }
            })?;
            let action = serde_yaml_ng::from_str(&text).map_err(|error| {
                InvalidSetupError::ActionInvalid {
                    path: file.display().to_string(),
                    reason: error.to_string(),
                }
            })?;
            return Ok(Self {
                dir: dir.to_path_buf(),
                action,
            });
        }
        Err(InvalidSetupError::ActionMissing {
            dir: dir.display().to_string(),
        })
    }
}
