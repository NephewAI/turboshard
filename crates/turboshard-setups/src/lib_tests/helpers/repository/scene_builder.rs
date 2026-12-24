//! This module builds the run that a repository's setups see: a runner and its
//! workspace.

use crate::lib_tests::helpers::find_expression_helper;
use secrecy::SecretString;
use std::io;
use std::path::PathBuf;

use super::test_repo::TestRepo;
use crate::{BaseEnv, JobContexts, LogSink, SetupContexts, StopGraces};
use crate::{RunContext, RunnerContext, RunnerDebug};

/// A repository seen as a runner and a run.
pub(crate) struct SceneBuilder<'r> {
    /// The checkout, temp and tool directories.
    repo: &'r TestRepo,
    /// The system of the runner.
    os: String,
    /// The architecture of the runner.
    arch: String,
    /// Whether the runner has a tool cache.
    tools: bool,
    /// The run, whose workspace is the checkout.
    run: RunContext,
    /// The `github-token` of the run step, if any.
    token: Option<SecretString>,
    /// The variables that the run step started with, besides `PATH`.
    env: BaseEnv,
    /// The `needs` context of the run.
    needs: serde_json::Value,
    /// The `vars` context of the run.
    vars: serde_json::Value,
    /// How long a cancelled step's process has to exit after each signal.
    graces: StopGraces,
}

impl<'r> SceneBuilder<'r> {
    /// Creates a Linux runner with a tool cache and a run that knows nothing.
    pub(crate) fn from_repo(repo: &'r TestRepo) -> Self {
        let run = RunContext {
            workspace: repo.work_dir(),
            ..RunContext::default()
        };
        Self {
            repo,
            os: String::from("Linux"),
            arch: String::from("X64"),
            tools: true,
            run,
            token: None,
            env: BaseEnv::default(),
            needs: serde_json::json!({}),
            vars: serde_json::json!({}),
            graces: StopGraces::default(),
        }
    }

    /// Returns the same run with a `needs` context.
    pub(crate) fn with_needs(self, needs: serde_json::Value) -> Self {
        Self { needs, ..self }
    }

    /// Returns the same run with these times for a cancelled process to exit.
    pub(crate) fn with_graces(self, graces: StopGraces) -> Self {
        Self { graces, ..self }
    }

    /// Returns the same run with a `vars` context.
    pub(crate) fn with_vars(self, vars: serde_json::Value) -> Self {
        Self { vars, ..self }
    }

    /// Returns the same run on another kind of runner, with or without a tool
    /// cache.
    pub(crate) fn with_runner(self, os: &str, arch: &str, tools: bool) -> Self {
        Self {
            os: os.to_owned(),
            arch: arch.to_owned(),
            tools,
            ..self
        }
    }

    /// Returns the same run with an event file.
    pub(crate) fn with_event(self, event: PathBuf) -> Self {
        let run = RunContext {
            event_path: Some(event),
            ..self.run
        };
        Self { run, ..self }
    }

    /// Returns the same run with `edit` applied to it.
    pub(crate) fn with_run(
        mut self,
        edit: impl FnOnce(&mut RunContext),
    ) -> Self {
        edit(&mut self.run);
        self
    }

    /// Returns the same run with these variables in its environment.
    pub(crate) fn with_env(self, env: BaseEnv) -> Self {
        Self { env, ..self }
    }

    /// Returns the same run with a `github-token`.
    pub(crate) fn with_token(self, token: SecretString) -> Self {
        Self {
            token: Some(token),
            ..self
        }
    }

    /// Builds the contexts, with a runner whose env is this build's `PATH`.
    pub(crate) fn build_contexts(&self) -> io::Result<SetupContexts> {
        let dir = self.repo.dir.path();
        let runner = RunnerContext {
            os: Some(self.os.clone()),
            arch: Some(self.arch.clone()),
            temp: Some(dir.join("temp")),
            tool_cache: self.tools.then(|| dir.join("tools")),
            name: None,
            debug: RunnerDebug::Off,
        };
        let contexts = SetupContexts::new(
            self.run.clone(),
            runner,
            self.repo.runner_env(),
            serde_json::json!({"name": "test 1/1"}),
            find_expression_helper(),
        )
        .map_err(io::Error::other)?
        .with_stop_graces(self.graces)
        .with_job_contexts(JobContexts {
            needs: self.needs.clone(),
            vars: self.vars.clone(),
        })
        .with_sink(LogSink::from(self.repo.log.clone()));
        let own = self.env.0.clone().into_iter();
        let contexts = own.fold(contexts, |contexts, (name, value)| {
            contexts.with_variable(name, value)
        });
        Ok(match &self.token {
            Some(token) => contexts.with_token(token.clone()),
            None => contexts,
        })
    }
}
