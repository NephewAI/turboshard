//! This module holds the files and the process of one step, where its file
//! commands are written.

mod effects;
mod process;
mod stop;

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{ExitStatus, Stdio};

use tokio::process::Command;
use tokio_util::sync::CancellationToken;

use crate::SetupError;
use crate::contexts::StopGraces;
use crate::decoding::decode_file_text;
use effects::StepFileTexts;
use stop::GroupLeader;

pub(crate) use effects::StepEffects;
pub(crate) use process::ProcessSpec;

/// The files that the commands of one step write to.
#[derive(Debug)]
pub(crate) struct StepFiles {
    /// The directory that holds the files. It is private to the user and
    /// removed when dropped.
    dir: tempfile::TempDir,
}

impl StepFiles {
    /// Creates empty files in a new directory under `temp`.
    pub(crate) async fn create_in_temp(
        temp: &Path,
    ) -> Result<Self, SetupError> {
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
        .map_err(SetupError::from_io_context(made))?;
        let files = Self { dir };
        for name in ["output", "env", "path", "state", "summary", "log"] {
            let path = files.file_in_dir(name);
            let context = format!("create {}", path.display());
            tokio::fs::write(&path, b"")
                .await
                .map_err(SetupError::from_io_context(context))?;
        }
        Ok(files)
    }

    /// Returns the path of a file in the step's directory.
    fn file_in_dir(&self, name: &str) -> PathBuf {
        self.dir.path().join(name)
    }

    /// Returns the path where the step's script is written.
    pub(crate) fn script_path(&self, extension: &str) -> PathBuf {
        self.file_in_dir(&format!("script.{extension}"))
    }

    /// Returns the variables that point a step at its files.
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

    /// Runs the process with its output going to the log file. A cancelled
    /// `cancel` token stops the process and fails with `Cancelled`.
    pub(crate) async fn run_logged_process(
        &self,
        process: ProcessSpec,
        cancel: &CancellationToken,
        graces: &StopGraces,
    ) -> Result<ExitStatus, SetupError> {
        let what = process.argv.join(" ");
        let log = tokio::fs::File::create(self.file_in_dir("log"))
            .await
            .map_err(SetupError::from_io_context("open the log"))?
            .into_std()
            .await;
        let twin = log
            .try_clone()
            .map_err(SetupError::from_io_context("open the log"))?;
        let mut command = Command::from(&process);
        command
            .stdin(Stdio::null())
            .stdout(Stdio::from(log))
            .stderr(Stdio::from(twin))
            .process_group(0)
            .kill_on_drop(true);
        let leader = command
            .spawn()
            .map(GroupLeader)
            .map_err(SetupError::from_io_context(format!("start `{what}`")))?;
        leader.finish_unless_cancelled(cancel, graces, &what).await
    }

    /// Reads the text of one of the files.
    async fn read_text_file(&self, name: &str) -> Result<String, SetupError> {
        let path = self.file_in_dir(name);
        let bytes = tokio::fs::read(&path).await.map_err(
            SetupError::from_io_context(format!("read {}", path.display())),
        )?;
        Ok(decode_file_text(&bytes))
    }

    /// Reads back what the step wrote, then removes the files.
    pub(crate) async fn read_effects(self) -> Result<StepEffects, SetupError> {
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
mod files_tests;
