//! The run a repository's setups see: a runner and its workspace.

use crate::tests::support::find_expression_helper;
use std::io;
use std::path::PathBuf;

use super::repo::Repo;
use crate::{BaseEnv, LogSink, MatrixContext, SetupContexts};
use crate::{
    RunContext, RunnerArch, RunnerContext, RunnerDebug, RunnerOs, SecretValue,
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
    /// The run, whose workspace is the checkout.
    run: RunContext,
    /// The run step's `github-token`, if any.
    token: Option<SecretValue>,
    /// Variables the run step started with, besides `PATH`.
    env: BaseEnv,
}

impl<'r> Scene<'r> {
    /// A Linux runner with a tool cache and a run that knows nothing.
    pub(in super::super) fn of(repo: &'r Repo) -> Self {
        let run = RunContext {
            workspace: Some(repo.work()),
            ..RunContext::default()
        };
        Self {
            repo,
            os: RunnerOs::Linux,
            arch: RunnerArch::X64,
            tools: true,
            run,
            token: None,
            env: BaseEnv::default(),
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
        let run = RunContext {
            event_path: Some(event),
            ..self.run
        };
        Self { run, ..self }
    }

    /// The same run with `edit` applied to it.
    pub(in super::super) fn with_run(
        mut self,
        edit: impl FnOnce(&mut RunContext),
    ) -> Self {
        edit(&mut self.run);
        self
    }

    /// The same run with these variables in its environment.
    pub(in super::super) fn with_env(self, env: BaseEnv) -> Self {
        Self { env, ..self }
    }

    /// The same run with a `github-token`.
    pub(in super::super) fn with_token(self, token: SecretValue) -> Self {
        Self {
            token: Some(token),
            ..self
        }
    }

    /// The contexts: a runner whose env is this build's `PATH`.
    pub(in super::super) fn contexts(&self) -> io::Result<SetupContexts> {
        let dir = self.repo.dir.path();
        let runner = RunnerContext {
            os: Some(self.os),
            arch: Some(self.arch),
            temp: Some(dir.join("temp")),
            tool_cache: self.tools.then(|| dir.join("tools")),
            name: None,
            debug: RunnerDebug::Off,
        };
        let mut env = self.repo.runner_env();
        env.0.extend(self.env.0.clone());
        let matrix =
            MatrixContext::from_entry(&serde_json::json!({"name": "test 1/1"}))
                .map_err(io::Error::other)?;
        let contexts = SetupContexts::new(
            self.run.clone(),
            runner,
            env,
            &matrix,
            (self.repo.work(), dir.join("temp")),
        )
        .map_err(io::Error::other)?
        .with_expressions(find_expression_helper())
        .with_sink(LogSink::to_writer(self.repo.log.clone()));
        Ok(match &self.token {
            Some(token) => contexts.with_token(token.clone()),
            None => contexts,
        })
    }
}
