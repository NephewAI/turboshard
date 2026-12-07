//! Where a command runs: the checkout and a scratch directory.

use std::path::PathBuf;

use eyre::{WrapErr as _, eyre};
use turboshard_turbo::AbsoluteSystemPathBuf;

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

impl TryFrom<&ProcessEnvironment> for CheckoutWorkspace {
    type Error = eyre::Report;

    /// The checkout and scratch directory the environment names.
    fn try_from(environment: &ProcessEnvironment) -> eyre::Result<Self> {
        let root = environment.workspace_path().ok_or_else(|| {
            eyre!(
                "there is no checkout to run in: set `GITHUB_WORKSPACE`, in a \
                 step after the checkout"
            )
        })?;
        let root = root.to_path_buf();
        let turbo_root = AbsoluteSystemPathBuf::try_from(root.as_path())
            .wrap_err_with(|| {
                format!(
                    "the checkout {} isn't an absolute path",
                    root.display()
                )
            })?;
        let temp = environment
            .runner
            .temp
            .clone()
            .unwrap_or_else(|| root.join(".turboshard").join("tmp"));
        std::fs::create_dir_all(&temp).wrap_err_with(|| {
            format!("couldn't make the scratch directory {}", temp.display())
        })?;
        Ok(Self {
            root,
            turbo_root,
            temp,
        })
    }
}
