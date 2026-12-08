//! This module builds the run that a repository's setups see: a runner and its
//! workspace.

use crate::lib_tests::scratch_repository::find_expression_helper;
use secrecy::SecretString;
use std::io;
use std::path::PathBuf;

use super::test_repo::TestRepo;
use crate::{BaseEnv, LogSink, SetupContexts};
use crate::{RunContext, RunnerArch, RunnerContext, RunnerDebug, RunnerOs};

/// A repository seen as a runner and a run.
pub(in super::super) struct SceneBuilder<'r> {
    /// The checkout, temp and tool directories.
    repo: &'r TestRepo,
    /// The system of the runner.
    os: RunnerOs,
    /// The architecture of the runner.
    arch: RunnerArch,
    /// Whether the runner has a tool cache.
    tools: bool,
    /// The run, whose workspace is the checkout.
    run: RunContext,
    /// The `github-token` of the run step, if any.
    token: Option<SecretString>,
    /// The variables that the run step started with, besides `PATH`.
    env: BaseEnv,
}

impl<'r> SceneBuilder<'r> {
    /// Creates a Linux runner with a tool cache and a run that knows nothing.
    pub(in super::super) fn from_repo(repo: &'r TestRepo) -> Self {
        let run = RunContext {
            workspace: repo.work_dir(),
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

    /// Returns the same run on another kind of runner, with or without a tool
    /// cache.
    pub(in super::super) fn with_runner(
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

    /// Returns the same run with an event file.
    pub(in super::super) fn with_event(self, event: PathBuf) -> Self {
        let run = RunContext {
            event_path: Some(event),
            ..self.run
        };
        Self { run, ..self }
    }

    /// Returns the same run with `edit` applied to it.
    pub(in super::super) fn with_run(
        mut self,
        edit: impl FnOnce(&mut RunContext),
    ) -> Self {
        edit(&mut self.run);
        self
    }

    /// Returns the same run with these variables in its environment.
    pub(in super::super) fn with_env(self, env: BaseEnv) -> Self {
        Self { env, ..self }
    }

    /// Returns the same run with a `github-token`.
    pub(in super::super) fn with_token(self, token: SecretString) -> Self {
        Self {
            token: Some(token),
            ..self
        }
    }

    /// Builds the contexts, with a runner whose env is this build's `PATH`.
    pub(in super::super) fn build_contexts(&self) -> io::Result<SetupContexts> {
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
        let contexts = SetupContexts::new(
            self.run.clone(),
            runner,
            env,
            &serde_json::json!({"name": "test 1/1"}),
            (self.repo.work_dir(), dir.join("temp")),
        )
        .map_err(io::Error::other)?
        .with_expressions(find_expression_helper())
        .with_sink(LogSink::from(self.repo.log.clone()));
        Ok(match &self.token {
            Some(token) => contexts.with_token(token.clone()),
            None => contexts,
        })
    }
}
