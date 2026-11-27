//! The run a repository's setups see: a Linux runner and its workspace.

use std::io;

use super::repo::Repo;
use crate::actions::setups::{BaseEnv, Contexts, Matrix, Sink};
use crate::environment::{
    Host, RunContext, RunnerArch, RunnerContext, RunnerDebug, RunnerOs,
    VarName, VarValue,
};

/// A repository seen as a runner and a run.
pub(super) struct Scene<'r>(pub(super) &'r Repo);

impl Scene<'_> {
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
            event_path: None,
            sha: None,
            git_ref: None,
            ref_name: None,
            head_ref: None,
            workspace: Some(self.0.work()),
        }
    }

    /// The contexts: a Linux runner whose env is this build's `PATH`.
    pub(super) fn contexts(&self) -> io::Result<Contexts> {
        let dir = self.0.dir.path();
        let runner = RunnerContext {
            os: Some(RunnerOs::Linux),
            arch: Some(RunnerArch::X64),
            temp: Some(dir.join("temp")),
            tool_cache: Some(dir.join("tools")),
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
            .with_sink(Sink::to(self.0.log.clone())))
    }
}
