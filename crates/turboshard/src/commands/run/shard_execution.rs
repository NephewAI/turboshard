//! The shard's setups and tasks, started, run and finished.

use std::io;
use std::sync::Arc;

use eyre::WrapErr as _;
use turboshard_plan::{CacheForce, EnvVar, Rendered};

use super::shard_settlement::ShardSettlement;
use super::setup_gate::SetupGate;
use super::shard_run::ShardRun;
use super::{RunLog, SetupLines};
use turboshard_setups::RunningSetups;
use turboshard_turbo::scheduler::InheritedPath;
use turboshard_turbo::shard::{
    ShardError, ShardOptions, ShardOutcome, ShardSignals, ShardTurboRun,
};

/// The variable every task gets: the shard's name.
const SHARD_VARIABLE: &str = "TURBOSHARD_SHARD";

impl ShardRun<'_> {
    /// Starts the setups, runs the shard, finishes the setups, then reports.
    pub(in crate::commands) async fn execute_shard(&self) -> eyre::Result<()> {
        let mut log = RunLog::new(io::stdout());
        log.write_header(self.shard_entry());
        let on = self.needed_setups();
        let provided = self.provided_setups();
        let contexts = self
            .make_contexts()
            .wrap_err("couldn't make the setups' contexts")?;
        let setups =
            RunningSetups::start_needed(&self.plan, &on, &provided, contexts);
        SetupLines(&mut log).add_started_lines(&on);
        let signals = ShardSignals::listen_for_signals()?;
        let ran = self.run_tasks(&setups, &signals).await;
        let settled = ShardSettlement::settle_shard(&ran, &setups, &on).await;
        let posts = setups.finish_posts(settled.status).await;
        let timings = setups.setup_timings().await;
        let mut lines = SetupLines(&mut log);
        lines.add_ready_lines(&timings);
        lines.add_post_lines(&posts);
        let outcome = ran.wrap_err("couldn't run the shard")?;
        self.finish_shard(&outcome, &settled, &setups, &mut log)
            .await
    }

    /// Runs the entry's tasks in process, the shard's name in every task's env.
    async fn run_tasks(
        &self,
        setups: &RunningSetups,
        signals: &ShardSignals,
    ) -> Result<ShardOutcome, ShardError> {
        let mut entry = self.shard_entry().clone();
        let name = Rendered::from(entry.name.to_string());
        entry.env.insert(EnvVar::from(SHARD_VARIABLE), name);
        let environment = self.environment;
        let path = environment.base_env().0.remove(&EnvVar::from("PATH"));
        let force = self.inputs.force.unwrap_or_default();
        let options = ShardOptions {
            force: CacheForce::from(force),
            settings: environment.turbo_settings(),
            inherited_path: InheritedPath(path),
            tag_rules: self.tags.clone(),
        };
        let root = self.workspace.turbo_root.clone();
        ShardTurboRun::new(
            root,
            &entry,
            Arc::new(SetupGate(setups.clone())),
            options,
        )
        .execute_tasks(signals)
        .await
    }
}
