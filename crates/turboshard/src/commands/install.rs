//! `command: install`: puts the binary on `PATH` and outputs where it is.

use std::io::Write;
use std::path::Path;
use std::process::ExitCode;

use crate::actions::protocol::{
    ActionOutput, OutputValue, Protocol, ProtocolError,
};
use crate::environment::Environment;
use crate::exit::{Classified, Exit};

/// The install command.
#[derive(Debug, Clone, Copy)]
pub struct Install;

/// Why the binary couldn't be put on `PATH`.
#[derive(Debug, thiserror::Error)]
pub enum InstallError {
    /// The environment doesn't know where the running binary is.
    #[error("couldn't find the running binary")]
    NoExecutable,
    /// The binary's path has no directory, or isn't text.
    #[error("the binary's path must be text with a directory")]
    BadBinaryPath,
    /// The runner's files couldn't be written.
    #[error("couldn't write the runner's files")]
    Protocol(#[from] ProtocolError),
}

impl Classified for InstallError {
    fn exit(&self) -> Exit {
        match self {
            Self::Protocol(protocol) => protocol.exit(),
            Self::NoExecutable | Self::BadBinaryPath => Exit::Other,
        }
    }
}

impl Install {
    /// Adds this binary's directory to `PATH` and outputs its path as `bin`.
    pub fn run(environment: &Environment) -> Result<ExitCode, InstallError> {
        let mut protocol = Protocol::live(&environment.files)?;
        let binary = environment
            .executable
            .as_deref()
            .ok_or(InstallError::NoExecutable)?;
        Self::publish(&mut protocol, binary)
    }

    /// Writes the `bin` output and the path entry for a binary.
    fn publish<L: Write, F: Write>(
        protocol: &mut Protocol<L, F>,
        binary: &Path,
    ) -> Result<ExitCode, InstallError> {
        let text = binary.to_str().ok_or(InstallError::BadBinaryPath)?;
        let directory = binary.parent().ok_or(InstallError::BadBinaryPath)?;
        protocol.add_path(directory)?;
        protocol.set_output(ActionOutput::Bin, &OutputValue::from(text))?;
        Ok(Exit::Success.code())
    }
}

#[cfg(test)]
mod tests;
