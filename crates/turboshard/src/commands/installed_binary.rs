//! `command: install`: puts the binary on `PATH` and outputs where it is.

use std::ffi::OsStr;
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::environment::ProcessEnvironment;
use turboshard_setups::protocol::{
    ActionOutput, ProtocolError, RunnerProtocol,
};

/// The file name that `PATH` lookup finds the binary by.
const BINARY_NAME: &str = "turboshard";

/// Why the binary couldn't be put on `PATH`.
#[derive(Debug, thiserror::Error)]
pub enum InstallError {
    /// The environment doesn't know where the running binary is.
    #[error("couldn't find the running binary")]
    NoExecutable,
    /// The binary's path has no directory, isn't text, or isn't `turboshard`.
    #[error("the binary's path must be text in a directory, named turboshard")]
    BadBinaryPath,
    /// The runner's files couldn't be written.
    #[error("couldn't write the runner's files")]
    RunnerProtocol(#[from] ProtocolError),
}

/// A turboshard binary in a directory, which `PATH` can find it by.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstalledBinary {
    /// The binary's path, as text.
    path: String,
    /// The directory `PATH` gets.
    directory: PathBuf,
}

impl TryFrom<&Path> for InstalledBinary {
    type Error = InstallError;

    fn try_from(binary: &Path) -> Result<Self, InstallError> {
        let path = binary.to_str().ok_or(InstallError::BadBinaryPath)?;
        (binary.file_name() == Some(OsStr::new(BINARY_NAME)))
            .then_some(())
            .ok_or(InstallError::BadBinaryPath)?;
        let directory = binary.parent().ok_or(InstallError::BadBinaryPath)?;
        Ok(Self {
            path: path.to_owned(),
            directory: directory.to_path_buf(),
        })
    }
}

impl TryFrom<&ProcessEnvironment> for InstalledBinary {
    type Error = InstallError;

    fn try_from(
        environment: &ProcessEnvironment,
    ) -> Result<Self, InstallError> {
        let binary = environment.executable.as_deref();
        Self::try_from(binary.ok_or(InstallError::NoExecutable)?)
    }
}

impl InstalledBinary {
    /// Adds the binary's directory to `PATH` and outputs its path as `bin`.
    pub fn put_on_path<L: Write, F: Write>(
        &self,
        protocol: &mut RunnerProtocol<L, F>,
    ) -> Result<(), InstallError> {
        protocol.add_path(&self.directory)?;
        Ok(protocol.set_output(ActionOutput::Bin, &self.path)?)
    }
}

#[cfg(test)]
mod tests;
