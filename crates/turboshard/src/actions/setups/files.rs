//! A step's file commands and process.

use std::collections::BTreeMap;
use std::hash::{BuildHasher, Hasher, RandomState};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::str::FromStr;

use tokio::process::Command;
use turboshard_plan::EnvVar;

use super::context::ProcessEnv;
use super::failure::RunError;
use super::scope::Effects;
use crate::actions::protocol::{
    EntryFile, EntryName, EntryValue, Keys, PathFile,
};
use crate::environment::Reason;
use crate::readiness::EnvValue;

/// The files one step's commands write to.
#[derive(Debug)]
pub(crate) struct StepFiles {
    /// The directory holding them.
    dir: PathBuf,
}

/// What a step wrote to its file commands.
#[derive(Debug, Default)]
pub(crate) struct StepEffects {
    /// `GITHUB_OUTPUT`, the last write of each name.
    pub(crate) outputs: BTreeMap<EntryName, EntryValue>,
    /// `GITHUB_ENV` and `GITHUB_PATH`.
    pub(crate) effects: Effects,
    /// `GITHUB_STATE`, the last write of each name.
    pub(crate) state: BTreeMap<EntryName, EntryValue>,
    /// `GITHUB_STEP_SUMMARY`.
    pub(crate) summary: String,
    /// What the process printed.
    pub(crate) printed: String,
}

/// How a process ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Finish {
    /// Exit status zero.
    Passed,
    /// Anything else, as text.
    Failed(Reason),
}

/// A process to run for a step.
#[derive(Debug)]
pub(crate) struct Process {
    /// The program and its arguments.
    pub(crate) argv: Vec<String>,
    /// Where it runs.
    pub(crate) directory: PathBuf,
    /// Its whole environment.
    pub(crate) env: ProcessEnv,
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

/// The text of each file a step wrote.
struct Texts {
    /// `GITHUB_OUTPUT`.
    output: String,
    /// `GITHUB_ENV`.
    env: String,
    /// `GITHUB_PATH`.
    path: String,
    /// `GITHUB_STATE`.
    state: String,
    /// `GITHUB_STEP_SUMMARY`.
    summary: String,
    /// What the process printed.
    log: String,
}

impl StepEffects {
    /// Reads the file commands the way the runner does.
    fn parse(texts: Texts) -> Result<Self, RunError> {
        let env = EntryFile::from_str(&texts.env)?;
        let path = PathFile::from(texts.path.as_str());
        Ok(Self {
            outputs: EntryFile::from_str(&texts.output)?
                .latest(Keys::IgnoreCase),
            effects: Effects {
                env: env
                    .latest(Keys::Exact)
                    .into_iter()
                    .map(|(k, v)| {
                        (
                            EnvVar::from(k.to_string()),
                            EnvValue::from(v.to_string()),
                        )
                    })
                    .collect(),
                path: path.directories().to_vec(),
            },
            state: EntryFile::from_str(&texts.state)?.latest(Keys::IgnoreCase),
            summary: texts.summary,
            printed: texts.log,
        })
    }
}

impl Process {
    /// The command, with only the environment given.
    fn command(&self) -> Result<Command, RunError> {
        let (program, args) =
            self.argv.split_first().ok_or_else(|| RunError::Io {
                what: Reason::from("run"),
                source: std::io::Error::other("an empty command"),
            })?;
        let mut command = Command::new(program);
        command
            .args(args)
            .current_dir(&self.directory)
            .env_clear()
            .envs(self.env.iter().map(|(k, v)| (k.as_ref(), v.as_ref())));
        Ok(command)
    }
}
