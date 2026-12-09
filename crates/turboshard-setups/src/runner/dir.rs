//! This module holds an action's directory and the metadata file inside it.

use std::path::{Path, PathBuf};

use github_actions_models::action::Action;
use turboshard_config::GithubYaml;

use crate::InvalidSetupError;
use crate::decoding::decode_file_text;

/// An action's directory together with its parsed metadata.
#[derive(Debug)]
pub(crate) struct ActionDir {
    /// The directory that holds the action's files.
    pub(crate) dir: PathBuf,
    /// The parsed `action.yml` or `action.yaml` file.
    pub(crate) action: Action,
}

impl ActionDir {
    /// Reads the metadata file of the action in `dir`, preferring `action.yml`
    /// over `action.yaml`.
    pub(crate) fn read_action_file(
        dir: &Path,
    ) -> Result<Self, InvalidSetupError> {
        for name in ["action.yml", "action.yaml"] {
            let file = dir.join(name);
            if !file.is_file() {
                continue;
            }
            let bytes = std::fs::read(&file).map_err(|error| {
                InvalidSetupError::ActionUnreadable {
                    path: file.display().to_string(),
                    reason: error.to_string(),
                }
            })?;
            let action = serde_saphyr::from_str_with_options(
                &decode_file_text(&bytes),
                GithubYaml::build_options(),
            )
            .map_err(|error| InvalidSetupError::ActionInvalid {
                path: file.display().to_string(),
                reason: error.to_string(),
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
