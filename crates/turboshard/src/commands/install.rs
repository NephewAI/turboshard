//! `command: install`: puts the binary on `PATH` and outputs where it is.

use std::ffi::OsStr;
use std::io::Write;
use std::path::Path;

use crate::environment::ProcessEnvironment;
use turboshard_setups::protocol::{
    ActionOutput, ProtocolError, RunnerProtocol,
};

/// The file name that `PATH` lookup finds the binary by.
const BINARY_NAME: &str = "turboshard";

/// The install command.
#[derive(Debug, Clone, Copy)]
pub struct InstallCommand;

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

impl InstallCommand {
    /// Adds this binary's directory to `PATH` and outputs its path as `bin`.
    pub fn put_binary_on_path(
        environment: &ProcessEnvironment,
    ) -> Result<(), InstallError> {
        let mut protocol = environment.files.open_protocol()?;
        let binary = environment
            .executable
            .as_deref()
            .ok_or(InstallError::NoExecutable)?;
        Self::write_path_and_bin_output(&mut protocol, binary)
    }

    /// Writes the `bin` output and the path entry for a binary.
    fn write_path_and_bin_output<L: Write, F: Write>(
        protocol: &mut RunnerProtocol<L, F>,
        binary: &Path,
    ) -> Result<(), InstallError> {
        let text = binary.to_str().ok_or(InstallError::BadBinaryPath)?;
        (binary.file_name() == Some(OsStr::new(BINARY_NAME)))
            .then_some(())
            .ok_or(InstallError::BadBinaryPath)?;
        let directory = binary.parent().ok_or(InstallError::BadBinaryPath)?;
        protocol.add_path(directory)?;
        Ok(protocol.set_output(ActionOutput::Bin, &String::from(text))?)
    }
}

#[cfg(test)]
mod tests;
