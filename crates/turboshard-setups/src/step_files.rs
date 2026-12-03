//! A step's file commands and process.

mod process_spec;
mod step_effects;

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Stdio;

use tokio::process::Command;

use super::run_error::RunError;
use step_effects::StepFileTexts;

pub(crate) use process_spec::{ProcessExit, ProcessSpec};
pub(crate) use step_effects::StepEffects;

/// The files one step's commands write to.
#[derive(Debug)]
pub(crate) struct StepFiles {
    /// The directory holding them, private to the user and removed on drop.
    dir: tempfile::TempDir,
}

impl StepFiles {
    /// Fresh, empty files in a new directory under `temp`.
    pub(crate) async fn create_in_temp(temp: &Path) -> Result<Self, RunError> {
        let made = format!("create a directory in {}", temp.display());
        let parent = temp.to_owned();
        let dir = tokio::task::spawn_blocking(move || {
            std::fs::create_dir_all(&parent)?;
            tempfile::Builder::new()
                .prefix("turboshard-step-")
                .permissions(std::fs::Permissions::from_mode(0o700))
                .tempdir_in(&parent)
        })
        .await
        .map_err(std::io::Error::other)
        .and_then(|dir| dir)
        .map_err(RunError::from_io_context(made))?;
        let files = Self { dir };
        for name in ["output", "env", "path", "state", "summary", "log"] {
            let path = files.file_in_dir(name);
            let context = format!("create {}", path.display());
            tokio::fs::write(&path, b"")
                .await
                .map_err(RunError::from_io_context(context))?;
        }
        Ok(files)
    }

    /// A file in the step's directory.
    fn file_in_dir(&self, name: &str) -> PathBuf {
        self.dir.path().join(name)
    }

    /// Where the step's script goes.
    pub(crate) fn script_path(&self, extension: &str) -> PathBuf {
        self.file_in_dir(&format!("script.{extension}"))
    }

    /// The variables that point a step at its files.
    pub(crate) fn step_variables(&self) -> [(&'static str, String); 5] {
        let shown = |name: &str| self.file_in_dir(name).display().to_string();
        [
            ("GITHUB_OUTPUT", shown("output")),
            ("GITHUB_ENV", shown("env")),
            ("GITHUB_PATH", shown("path")),
            ("GITHUB_STATE", shown("state")),
            ("GITHUB_STEP_SUMMARY", shown("summary")),
        ]
    }

    /// Runs the process with its output going to the log file.
    pub(crate) async fn run_logged_process(
        &self,
        process: ProcessSpec,
    ) -> Result<ProcessExit, RunError> {
        let what = process.argv.join(" ");
        let log = tokio::fs::File::create(self.file_in_dir("log"))
            .await
            .map_err(RunError::from_io_context("open the log"))?
            .into_std()
            .await;
        let twin = log
            .try_clone()
            .map_err(RunError::from_io_context("open the log"))?;
        let mut command = Command::from(&process);
        let status = command
            .stdin(Stdio::null())
            .stdout(Stdio::from(log))
            .stderr(Stdio::from(twin))
            .kill_on_drop(true)
            .status()
            .await
            .map_err(RunError::from_io_context(format!("start `{what}`")))?;
        Ok(if status.success() {
            ProcessExit::Passed
        } else {
            ProcessExit::Failed(status.to_string())
        })
    }

    /// The text of one of the files.
    async fn read_text_file(&self, name: &str) -> Result<String, RunError> {
        let path = self.file_in_dir(name);
        let bytes =
            tokio::fs::read(&path)
                .await
                .map_err(RunError::from_io_context(format!(
                    "read {}",
                    path.display()
                )))?;
        Ok(String::from_utf8_lossy(&bytes).into_owned())
    }

    /// Reads back what the step wrote, then removes the files.
    pub(crate) async fn read_effects(self) -> Result<StepEffects, RunError> {
        let texts = StepFileTexts {
            output: self.read_text_file("output").await?,
            env: self.read_text_file("env").await?,
            path: self.read_text_file("path").await?,
            state: self.read_text_file("state").await?,
            summary: self.read_text_file("summary").await?,
            log: self.read_text_file("log").await?,
        };
        StepEffects::from_texts(texts)
    }
}

#[cfg(test)]
mod tests;
