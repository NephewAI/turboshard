//! The shard run state, built from the inputs, the config and the checked
//! setups.

use std::collections::BTreeSet;
use std::time::Instant;

use turboshard_plan::{
    BatchRules, CapFlag, CapName, Event, MatrixEntry, TracesConfig,
};
use turboshard_turbo::TraceSettings;

use crate::commands::run::failure_cancellation::FailureCancellation;
use crate::commands::{
    CheckoutWorkspace, LocatedCheckErrors, PlanInputs, RunInputs,
};
use crate::environment::ProcessEnvironment;
use turboshard_config::LoadedConfig;
use turboshard_setups::{SetupContexts, SetupPlan};

/// A shard that is ready to start, with its config read and its setups checked.
pub(in crate::commands) struct ShardRun<'a> {
    /// The inputs of the `run` command.
    pub(super) inputs: &'a RunInputs,
    /// The shard's entry, read from the stored plan.
    entry: MatrixEntry,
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
    /// The tasks that run as one tool invocation per shard, from the config's
    /// `batch`.
    pub(super) batch_rules: BatchRules,
    /// Whether sampled runs record traces and which tasks they trace, from the
    /// config's `traces`.
    pub(super) traces: TracesConfig,
    /// The setups, already checked against the checkout.
    pub(super) plan: SetupPlan,
    /// The cancellation of the run at the shard's first failed task, timed
    /// from the moment the shard was built.
    pub(super) cancellation: FailureCancellation,
}

impl<'a> ShardRun<'a> {
    /// Reads the shard's entry from the stored plan, then builds the run.
    pub(in crate::commands) async fn read_shard(
        inputs: &'a RunInputs,
        environment: &'a ProcessEnvironment,
    ) -> eyre::Result<Self> {
        let workspace = CheckoutWorkspace::try_from(environment)?;
        let temp = workspace.temp.clone();
        let entry = environment.read_shard_entry(&inputs.shard.0, temp).await?;
        Self::new(inputs, entry, workspace, environment)
    }

    /// Reads the config and checks every setup, using the default config path
    /// when the input is unset.
    pub(in crate::commands) fn new(
        inputs: &'a RunInputs,
        entry: MatrixEntry,
        workspace: CheckoutWorkspace,
        environment: &'a ProcessEnvironment,
    ) -> eyre::Result<Self> {
        let root = &workspace.root;
        let name = inputs.config.clone();
        let name = name.unwrap_or_else(PlanInputs::default_config);
        let loaded = LoadedConfig::read_in(root, &name)
            .map_err(|error| environment.draw_located(&error))?;
        let plan = LocatedCheckErrors::check_against_checkout(&loaded)
            .map_err(|error| environment.draw_located(&error))?;
        Ok(Self {
            inputs,
            entry,
            environment,
            cancellation: FailureCancellation::new(environment, Instant::now()),
            workspace,
            cancel_on: loaded.config.cancel_on_failure.clone(),
            before_tasks: loaded.config.before_tasks.iter().cloned().collect(),
            batch_rules: loaded.config.batch.clone(),
            traces: loaded.config.traces.clone(),
            plan,
        })
    }

    /// Gives the shard's matrix entry from the stored plan.
    pub(super) const fn shard_entry(&self) -> &MatrixEntry {
        &self.entry
    }

    /// Gives what the run traces when this run is one of the sampled ones, so
    /// that every shard of a sampled run records together; `None` otherwise.
    pub(super) fn trace_settings(&self) -> Option<TraceSettings> {
        let run = &self.environment.guaranteed;
        self.traces
            .is_recording(run.run_id)
            .then(|| TraceSettings {
                tasks: self.traces.tasks.clone(),
                run: run.run_id,
                attempt: run.run_attempt,
                shard: self.shard_entry().name.clone(),
            })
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
        let matrix = serde_json::to_value(self.shard_entry())?;
        let contexts = self.environment.build_setup_contexts(matrix)?;
        Ok(contexts.with_job_contexts(self.inputs.read_job_contexts()))
    }
}
