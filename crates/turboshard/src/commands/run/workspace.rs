//! Where a shard runs: the checkout and a scratch directory.

use std::path::PathBuf;

use super::RunError;
use crate::actions::protocol::Message;
use crate::environment::Environment;

/// The checkout, and where the run keeps its files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Workspace {
    /// The repository's root.
    pub root: PathBuf,
    /// `RUNNER_TEMP`, else `.turboshard/tmp` in the checkout.
    pub temp: PathBuf,
}

impl Workspace {
    /// The checkout and scratch directory the environment names.
    pub fn of(environment: &Environment) -> Result<Self, RunError> {
        let root = environment.workspace().ok_or(RunError::NoWorkspace)?;
        let root = root.to_path_buf();
        let temp = environment
            .runner
            .temp
            .clone()
            .unwrap_or_else(|| root.join(".turboshard").join("tmp"));
        std::fs::create_dir_all(&temp).map_err(|source| RunError::Write {
            what: Message::from(temp.display().to_string()),
            source,
        })?;
        Ok(Self { root, temp })
    }
}
