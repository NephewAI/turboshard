//! The run a repository's setups see: a runner and its workspace.

use std::io;
use std::path::PathBuf;

use super::repo::Repo;
use crate::actions::setups::{BaseEnv, Contexts, Matrix, Sink};
use crate::environment::{
    Host, RunContext, RunnerArch, RunnerContext, RunnerDebug, RunnerOs,
    VarName, VarValue,
};

/// A repository seen as a runner and a run.
pub(in super::super) struct Scene<'r> {
    /// The checkout, temp and tools.
    repo: &'r Repo,
    /// The runner's system.
    os: RunnerOs,
    /// The runner's architecture.
    arch: RunnerArch,
    /// Whether the runner has a tool cache.
    tools: bool,
    /// The event file, if the run has one.
    event: Option<PathBuf>,
}

impl<'r> Scene<'r> {
    /// A Linux runner with a tool cache and no event.
    pub(in super::super) fn of(repo: &'r Repo) -> Self {
        Self {
            repo,
            os: RunnerOs::Linux,
            arch: RunnerArch::X64,
            tools: true,
            event: None,
        }
    }

    /// The same run on another kind of runner, with or without a tool cache.
    pub(in super::super) fn on(
        self,
        os: RunnerOs,
        arch: RunnerArch,
        tools: bool,
    ) -> Self {
        Self {
            os,
            arch,
            tools,
            ..self
        }
    }

    /// The same run with an event file.
    pub(in super::super) fn with_event(self, event: PathBuf) -> Self {
        Self {
            event: Some(event),
            ..self
        }
    }

    /// The run, with the checkout as its workspace.
    fn run_context(&self) -> RunContext {
        RunContext {
            host: Host::Github,
            repository: None,
            api_url: None,
            server_url: None,
            run_id: None,
            run_attempt: None,
            workflow_ref: None,
            event_name: None,
            event_path: self.event.clone(),
            sha: None,
            git_ref: None,
            ref_name: None,
            head_ref: None,
            workspace: Some(self.repo.work()),
        }
    }

    /// The contexts: a runner whose env is this build's `PATH`.
    pub(in super::super) fn contexts(&self) -> io::Result<Contexts> {
        let dir = self.repo.dir.path();
        let runner = RunnerContext {
            os: Some(self.os),
            arch: Some(self.arch),
            temp: Some(dir.join("temp")),
            tool_cache: self.tools.then(|| dir.join("tools")),
            name: None,
            debug: RunnerDebug::Off,
        };
        let path = option_env!("PATH").unwrap_or("/usr/bin:/bin");
        let env: BaseEnv = [(VarName::from("PATH"), VarValue::from(path))]
            .into_iter()
            .collect();
        let matrix = Matrix::of(&serde_json::json!({"name": "test 1/1"}))
            .map_err(io::Error::other)?;
        Ok(Contexts::new(self.run_context(), runner, env, &matrix)
            .map_err(io::Error::other)?
            .with_sink(Sink::to(self.repo.log.clone())))
    }
}
