//! The checkout directory and scratch directory that a command works in.

use std::path::PathBuf;

use eyre::{WrapErr as _, eyre};
use turboshard_turbo::AbsoluteSystemPathBuf;

use crate::environment::ProcessEnvironment;

/// # Checkout Workspace
///
/// The repository checkout a command works on, plus the scratch directory where
/// it keeps its files.
#[derive(Debug, Clone)]
pub struct CheckoutWorkspace {
    /// The root of the repository checkout, taken from `GITHUB_WORKSPACE`.
    pub root: PathBuf,
    /// The same root as an absolute path in the form turbo requires.
    pub turbo_root: AbsoluteSystemPathBuf,
    /// The scratch directory, which is `RUNNER_TEMP` or else `.turboshard/tmp`
    /// inside the checkout.
    pub temp: PathBuf,
}

impl TryFrom<&ProcessEnvironment> for CheckoutWorkspace {
    type Error = eyre::Report;

    /// Reads the checkout from `GITHUB_WORKSPACE` and creates the scratch
    /// directory if it is missing.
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
