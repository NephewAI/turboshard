//! A shard ready to start: its config read and its setups checked.

use std::collections::BTreeSet;

use std::sync::Arc;

use turboshard_plan::{CapFlag, CapName, Event, MatrixEntry, TagRules};

use super::RunError;
use crate::actions::api::GitHubClient;
use crate::commands::{
    CheckoutWorkspace, PlanInputs, RunInputs, LocatedCheckErrors,
};
use crate::environment::ProcessEnvironment;
use turboshard_config::LoadedConfig;
use turboshard_setups::{MatrixContext, SetupContexts, SetupPlan};

/// A shard ready to start: its config read and its setups checked.
pub(in crate::commands) struct ShardRun<'a> {
    /// The inputs.
    pub(super) inputs: &'a RunInputs,
    /// The run's environment.
    pub(super) environment: &'a ProcessEnvironment,
    /// The checkout and scratch directory.
    pub(super) workspace: CheckoutWorkspace,
    /// The events where a failed shard cancels the run.
    pub(super) cancel_on: Vec<Event>,
    /// The config's tag rules.
    pub(super) tags: TagRules,
    /// The checked setups.
    pub(super) plan: SetupPlan,
}

impl<'a> ShardRun<'a> {
    /// Reads the config and checks every setup.
    pub(in crate::commands) fn new(
        inputs: &'a RunInputs,
        environment: &'a ProcessEnvironment,
    ) -> Result<Self, RunError> {
        let workspace = CheckoutWorkspace::from_checkout(environment)?;
        let named = inputs.config.clone();
        let named = named.unwrap_or_else(PlanInputs::default_config);
        let name = named;
        let loaded = LoadedConfig::read_in(&workspace.root, &name)?;
        let plan =
            LocatedCheckErrors::check_against_checkout(&loaded, &workspace.root)?;
        Ok(Self {
            inputs,
            environment,
            workspace,
            cancel_on: loaded.config.run.cancel_on_failure.clone(),
            tags: loaded.config.tags.clone(),
            plan,
        })
    }

    /// The matrix entry.
    pub(super) const fn shard_entry(&self) -> &MatrixEntry {
        &self.inputs.shard.0
    }

    /// The setup capabilities the entry turns on.
    pub(super) fn needed_setups(&self) -> BTreeSet<CapName> {
        let flags = self.shard_entry().needs.iter();
        flags
            .filter(|(_, flag)| **flag == CapFlag::On)
            .map(|(name, _)| name.clone())
            .collect()
    }

    /// The capabilities the entry's pool has, which no setup starts for.
    pub(super) fn provided_setups(&self) -> BTreeSet<CapName> {
        self.shard_entry().has.keys().cloned().collect()
    }

    /// What the setups read from the run.
    pub(super) fn make_contexts(&self) -> Result<SetupContexts, RunError> {
        let environment = self.environment;
        let matrix = MatrixContext::from_entry(self.shard_entry())?;
        let mut contexts = SetupContexts::new(
            environment.run.clone(),
            environment.runner.clone(),
            environment.base_env(),
            &matrix,
            (self.workspace.root.clone(), self.workspace.temp.clone()),
        )?;
        if let Some(helper) = environment.expressions.clone() {
            contexts = contexts.with_expressions(helper);
        }
        if let Some(summary) = &environment.files.summary {
            contexts = contexts.with_summary(summary.clone());
        }
        let github = environment.github_token().map(|token| {
            GitHubClient::from_environment(environment)
                .map(|github| (token, github))
        });
        Ok(match github.transpose()? {
            Some((token, github)) => {
                contexts.with_token(token).with_zipballs(Arc::new(github))
            }
            None => contexts,
        })
    }
}
