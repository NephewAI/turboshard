//! Where a command runs: the checkout and a scratch directory.

use std::path::PathBuf;

use turboshard_turbo::{AbsoluteSystemPathBuf, PathError};

use crate::environment::ProcessEnvironment;

/// The checkout, and where the command keeps its files.
#[derive(Debug, Clone)]
pub struct CheckoutWorkspace {
    /// The repository's root.
    pub root: PathBuf,
    /// The root as turbo takes it.
    pub turbo_root: AbsoluteSystemPathBuf,
    /// `RUNNER_TEMP`, else `.turboshard/tmp` in the checkout.
    pub temp: PathBuf,
}

/// Why there is no workspace to run in.
#[derive(Debug, thiserror::Error)]
pub enum WorkspaceError {
    /// Neither `GITHUB_WORKSPACE` nor the working directory is known.
    #[error(
        "there is no checkout to run in: set `GITHUB_WORKSPACE`, in a step \
         after the checkout"
    )]
    Unknown,
    /// The checkout's path isn't absolute.
    #[error("the checkout isn't an absolute path")]
    Relative(#[from] PathError),
    /// The scratch directory couldn't be made.
    #[error("couldn't make {}", path.display())]
    Scratch {
        /// The directory.
        path: PathBuf,
        /// What the disk said.
        source: std::io::Error,
    },
}

impl TryFrom<&ProcessEnvironment> for CheckoutWorkspace {
    type Error = WorkspaceError;

    /// The checkout and scratch directory the environment names.
    fn try_from(
        environment: &ProcessEnvironment,
    ) -> Result<Self, WorkspaceError> {
        let root = environment
            .workspace_path()
            .ok_or(WorkspaceError::Unknown)?;
        let root = root.to_path_buf();
        let turbo_root = AbsoluteSystemPathBuf::try_from(root.as_path())?;
        let temp = environment
            .runner
            .temp
            .clone()
            .unwrap_or_else(|| root.join(".turboshard").join("tmp"));
        std::fs::create_dir_all(&temp).map_err(|source| {
            WorkspaceError::Scratch {
                path: temp.clone(),
                source,
            }
        })?;
        Ok(Self {
            root,
            turbo_root,
            temp,
        })
    }
}
