//! A shard ready to start: its config read and its setups checked.

use std::collections::BTreeSet;

use turbopath::AbsoluteSystemPathBuf;
use turboshard_plan::{CapFlag, CapName, Event, MatrixEntry};

use super::{Connection, RunError, Workspace};
use crate::actions::protocol::SourcePath;
use crate::actions::setups::Setup;
use crate::actions::setups::{Contexts, Matrix, SetupPlan};
use crate::commands::Recipes;
use crate::commands::{ConfigPath, RunInputs};
use crate::config::Loaded;
use crate::environment::{Environment, Reason, RunContext, RunnerContext};

/// A shard ready to start: its config read and its setups checked.
pub(super) struct Prepared<'a> {
    /// The inputs.
    pub(super) inputs: &'a RunInputs,
    /// The run's environment.
    pub(super) environment: &'a Environment,
    /// The checkout and scratch directory.
    pub(super) workspace: Workspace,
    /// The checkout, as turbo wants it.
    pub(super) root: AbsoluteSystemPathBuf,
    /// The events where a failed shard cancels the run.
    pub(super) cancel_on: Vec<Event>,
    /// The checked setups.
    pub(super) plan: SetupPlan,
}

impl<'a> Prepared<'a> {
    /// Reads the config and checks every setup.
    pub(super) fn new(
        inputs: &'a RunInputs,
        environment: &'a Environment,
    ) -> Result<Self, RunError> {
        let workspace = Workspace::of(environment)?;
        let named = inputs.config.clone();
        let named = named.unwrap_or_else(ConfigPath::standard);
        let config = workspace.root.join(named.as_ref());
        let path = SourcePath::from(config.display().to_string());
        let loaded = Loaded::read(&path)?;
        let setups =
            Vec::<Setup>::try_from(Recipes(&loaded.config.capabilities))?;
        let plan = SetupPlan::check(setups, &workspace.root)?;
        let root = AbsoluteSystemPathBuf::try_from(workspace.root.as_path())
            .map_err(|error| RunError::Root(Reason::from(error.to_string())))?;
        Ok(Self {
            inputs,
            environment,
            workspace,
            root,
            cancel_on: loaded.config.run.cancel_on_failure,
            plan,
        })
    }

    /// The matrix entry.
    pub(super) const fn entry(&self) -> &MatrixEntry {
        &self.inputs.shard.0
    }

    /// The setup capabilities the entry turns on.
    pub(super) fn on(&self) -> BTreeSet<CapName> {
        let flags = self.entry().needs.iter();
        flags
            .filter(|(_, flag)| **flag == CapFlag::On)
            .map(|(name, _)| name.clone())
            .collect()
    }

    /// What the setups read from the run.
    pub(super) fn contexts(&self) -> Result<Contexts, RunError> {
        let environment = self.environment;
        let run = RunContext {
            workspace: Some(self.workspace.root.clone()),
            ..environment.run.clone()
        };
        let runner = RunnerContext {
            temp: Some(self.workspace.temp.clone()),
            ..environment.runner.clone()
        };
        let matrix = Matrix::of(self.entry())?;
        let mut contexts =
            Contexts::new(run, runner, environment.base_env(), &matrix)?;
        if let Some(token) = environment.github_token() {
            contexts = contexts.with_token(token);
        }
        if let Some(summary) = &environment.files.summary {
            contexts = contexts.with_summary(summary.clone());
        }
        if let Some(github) = Connection(environment).client()? {
            contexts = contexts.with_github(github);
        }
        Ok(contexts)
    }
}

#[cfg(test)]
mod tests;
