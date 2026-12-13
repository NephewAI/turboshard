//! The shard run state, built from the inputs, the config and the checked
//! setups.

use std::collections::BTreeSet;

use std::sync::Arc;

use turboshard_plan::{CapFlag, CapName, Event, MatrixEntry};

use crate::commands::{
    CheckoutWorkspace, LocatedCheckErrors, PlanInputs, RunInputs,
};
use crate::environment::ProcessEnvironment;
use crate::github::GitHubClient;
use turboshard_config::LoadedConfig;
use turboshard_setups::{SetupContexts, SetupPlan};

/// A shard that is ready to start, with its config read and its setups checked.
pub(in crate::commands) struct ShardRun<'a> {
    /// The inputs of the `run` command.
    pub(super) inputs: &'a RunInputs,
    /// The captured environment of the run.
    pub(super) environment: &'a ProcessEnvironment,
    /// The checkout and the scratch directory.
    pub(super) workspace: CheckoutWorkspace,
    /// The events for which a failed shard cancels the whole run, from the
    /// config's `cancel-on-failure`.
    pub(super) cancel_on: Vec<Event>,
    /// The setups that turbo waits for before it starts any task, from the
    /// config's `before-tasks`.
    pub(super) before_tasks: BTreeSet<CapName>,
    /// The setups, already checked against the checkout.
    pub(super) plan: SetupPlan,
}

impl<'a> ShardRun<'a> {
    /// Reads the config and checks every setup, using the default config path
    /// when the input is unset.
    pub(in crate::commands) fn new(
        inputs: &'a RunInputs,
        environment: &'a ProcessEnvironment,
    ) -> eyre::Result<Self> {
        let workspace = CheckoutWorkspace::try_from(environment)?;
        let root = &workspace.root;
        let name = inputs.config.clone();
        let name = name.unwrap_or_else(PlanInputs::default_config);
        let loaded = LoadedConfig::read_in(root, &name)
            .map_err(|error| environment.draw_located(&error))?;
        let plan = LocatedCheckErrors::check_against_checkout(&loaded)
            .map_err(|error| environment.draw_located(&error))?;
        Ok(Self {
            inputs,
            environment,
            workspace,
            cancel_on: loaded.config.cancel_on_failure.clone(),
            before_tasks: loaded.config.before_tasks.iter().cloned().collect(),
            plan,
        })
    }

    /// Gives the shard's matrix entry from the `shard` input.
    pub(super) const fn shard_entry(&self) -> &MatrixEntry {
        &self.inputs.shard.0
    }

    /// Lists the setup capabilities that the matrix entry turns on.
    pub(super) fn needed_setups(&self) -> BTreeSet<CapName> {
        let flags = self.shard_entry().needs.iter();
        flags
            .filter(|(_, flag)| **flag == CapFlag::On)
            .map(|(name, _)| name.clone())
            .collect()
    }

    /// Lists the setups that turbo waits for in this shard: the config's
    /// `before-tasks` that the matrix entry turns on.
    pub(super) fn before_tasks(&self) -> BTreeSet<CapName> {
        let needed = self.needed_setups();
        self.before_tasks.intersection(&needed).cloned().collect()
    }

    /// Lists the capabilities that the entry's pool already has, for which no
    /// setup starts.
    pub(super) fn provided_setups(&self) -> BTreeSet<CapName> {
        self.shard_entry().has.keys().cloned().collect()
    }

    /// Builds the contexts that the setups read from the run, such as the token
    /// and the job summary file.
    pub(super) fn make_contexts(&self) -> eyre::Result<SetupContexts> {
        let environment = self.environment;
        let mut contexts = SetupContexts::new(
            environment.run.clone(),
            environment.runner.clone(),
            environment.base_env(),
            serde_json::to_value(self.shard_entry())?,
        )?;
        if let Some(helper) = environment.expressions.clone() {
            contexts = contexts.with_expressions(helper);
        }
        contexts = contexts.with_job_contexts(self.inputs.read_job_contexts());
        if let Some(summary) = &environment.files.summary {
            contexts = contexts.with_summary(summary.clone());
        }
        let github = environment.github_token().map(|token| {
            GitHubClient::try_from(environment).map(|github| (token, github))
        });
        Ok(match github.transpose()? {
            Some((token, github)) => {
                contexts.with_token(token).with_zipballs(Arc::new(github))
            }
            None => contexts,
        })
    }
}
