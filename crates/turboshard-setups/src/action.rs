//! An action's directory and its `action.yml`.

use std::path::{Path, PathBuf};

use github_actions_models::action::Action;

/// Why an action's metadata couldn't be read.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ActionError {
    /// Neither `action.yml` nor `action.yaml` is in the directory.
    #[error("`{dir}` has no action.yml or action.yaml")]
    Missing {
        /// The directory.
        dir: String,
    },
    /// The file couldn't be read.
    #[error("couldn't read `{path}`: {reason}")]
    Unreadable {
        /// The file.
        path: String,
        /// Why.
        reason: String,
    },
    /// The file isn't an action's metadata.
    #[error("`{path}` isn't a valid action: {reason}")]
    Invalid {
        /// The file.
        path: String,
        /// What the parser said.
        reason: String,
    },
}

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
    pub(crate) fn read_action_file(dir: &Path) -> Result<Self, ActionError> {
        for name in ["action.yml", "action.yaml"] {
            let file = dir.join(name);
            if !file.is_file() {
                continue;
            }
            let text = std::fs::read_to_string(&file).map_err(|error| {
                ActionError::Unreadable {
                    path: file.display().to_string(),
                    reason: error.to_string(),
                }
            })?;
            let action = serde_yaml_ng::from_str(&text).map_err(|error| {
                ActionError::Invalid {
                    path: file.display().to_string(),
                    reason: error.to_string(),
                }
            })?;
            return Ok(Self {
                dir: dir.to_path_buf(),
                action,
            });
        }
        Err(ActionError::Missing {
            dir: dir.display().to_string(),
        })
    }
}
