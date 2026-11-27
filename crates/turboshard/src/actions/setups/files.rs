//! A step's file commands and process.

mod effects;
mod process;

use std::hash::{BuildHasher, Hasher, RandomState};
use std::path::{Path, PathBuf};
use std::process::Stdio;

use super::failure::RunError;
use crate::environment::Reason;
use effects::Texts;

pub(crate) use effects::StepEffects;
pub(crate) use process::{Finish, Process};

/// The files one step's commands write to.
#[derive(Debug)]
pub(crate) struct StepFiles {
    /// The directory holding them.
    dir: PathBuf,
}

impl StepFiles {
    /// Fresh, empty files under `temp`, named by `serial`.
    pub(crate) async fn create(
        temp: &Path,
        serial: u64,
    ) -> Result<Self, RunError> {
        let salt = RandomState::new().build_hasher().finish();
        let dir = temp.join(format!("turboshard-step-{salt:x}-{serial}"));
        tokio::fs::create_dir_all(&dir)
            .await
            .map_err(RunError::io(format!("create {}", dir.display())))?;
        let files = Self { dir };
        for name in ["output", "env", "path", "state", "summary", "log"] {
            let path = files.at(name);
            tokio::fs::write(&path, b"")
                .await
                .map_err(RunError::io(format!("create {}", path.display())))?;
        }
        Ok(files)
    }

    /// A file in the step's directory.
    fn at(&self, name: &str) -> PathBuf {
        self.dir.join(name)
    }

    /// Where the step's script goes.
    pub(crate) fn script(&self, extension: &str) -> PathBuf {
        self.at(&format!("script.{extension}"))
    }

    /// The variables that point a step at its files.
    pub(crate) fn variables(&self) -> [(&'static str, String); 5] {
        let shown = |name: &str| self.at(name).display().to_string();
        [
            ("GITHUB_OUTPUT", shown("output")),
            ("GITHUB_ENV", shown("env")),
            ("GITHUB_PATH", shown("path")),
            ("GITHUB_STATE", shown("state")),
            ("GITHUB_STEP_SUMMARY", shown("summary")),
        ]
    }

    /// Runs the process with its output going to the log file.
    pub(crate) async fn run(
        &self,
        process: Process,
    ) -> Result<Finish, RunError> {
        let what = process.argv.join(" ");
        let log = tokio::fs::File::create(self.at("log"))
            .await
            .map_err(RunError::io("open the log"))?
            .into_std()
            .await;
        let twin = log.try_clone().map_err(RunError::io("open the log"))?;
        let mut command = process.command()?;
        let status = command
            .stdin(Stdio::null())
            .stdout(Stdio::from(log))
            .stderr(Stdio::from(twin))
            .kill_on_drop(true)
            .status()
            .await
            .map_err(RunError::io(format!("start `{what}`")))?;
        Ok(if status.success() {
            Finish::Passed
        } else {
            Finish::Failed(Reason::from(status.to_string()))
        })
    }

    /// The text of one of the files.
    async fn text(&self, name: &str) -> Result<String, RunError> {
        let path = self.at(name);
        let bytes = tokio::fs::read(&path)
            .await
            .map_err(RunError::io(format!("read {}", path.display())))?;
        Ok(String::from_utf8_lossy(&bytes).into_owned())
    }

    /// Reads back what the step wrote, then removes the files.
    pub(crate) async fn read(self) -> Result<StepEffects, RunError> {
        let texts = Texts {
            output: self.text("output").await?,
            env: self.text("env").await?,
            path: self.text("path").await?,
            state: self.text("state").await?,
            summary: self.text("summary").await?,
            log: self.text("log").await?,
        };
        tokio::fs::remove_dir_all(&self.dir).await.ok();
        StepEffects::parse(texts)
    }
}
