//! The shard's tasks and setups, started, run and finished.

use std::io;
use std::process::ExitCode;
use std::sync::Arc;

use turboshard_plan::{CacheForce, EnvVar, Rendered};

use super::finish::Finish;
use super::prepared::Prepared;
use super::settled::Settled;
use super::{RunLog, SetupLines};
use crate::actions::setups::Setups;
use crate::environment::VarName;
use crate::exit::{Context, Failure};
use crate::turbo::order::BasePath;
use crate::turbo::settings::TurboSettings;
use crate::turbo::shard::{
    ForceMode, Shard, ShardError, ShardOptions, ShardOutcome,
};

/// The variable every task gets: the shard's name.
const SHARD_VARIABLE: &str = "TURBOSHARD_SHARD";

/// A prepared shard, being run.
pub(super) struct Execution<'a>(pub(super) &'a Prepared<'a>);

impl Execution<'_> {
    /// Starts the setups, runs the shard, finishes the setups, then reports.
    pub(super) async fn go(&self) -> Result<ExitCode, Failure> {
        let prepared = self.0;
        let mut log = RunLog::new(io::stdout());
        log.header(prepared.entry());
        let on = prepared.on();
        let contexts = prepared
            .contexts()
            .context("couldn't make the setups' contexts")?;
        let setups = Setups::start(&prepared.plan, &on, contexts);
        SetupLines(&mut log).started(&on);
        let ran = self.shard(&setups).await;
        let settled = Settled::of(&ran, &setups, &on).await;
        let posts = setups.finish(settled.status).await;
        let timings = setups.timings().await;
        let mut lines = SetupLines(&mut log);
        lines.ready(&timings);
        lines.posts(&posts);
        let outcome = ran.context("couldn't run the shard")?;
        let finish = Finish {
            prepared,
            outcome: &outcome,
            settled: &settled,
            timings: &timings,
        };
        finish.run(&mut log).await
    }

    /// Runs the entry's tasks in process, the shard's name in every task's env.
    async fn shard(&self, setups: &Setups) -> Result<ShardOutcome, ShardError> {
        let prepared = self.0;
        let mut entry = prepared.entry().clone();
        let name = Rendered::from(entry.name.to_string());
        entry.env.insert(EnvVar::from(SHARD_VARIABLE), name);
        let environment = prepared.environment;
        let path = environment.base_env().0.remove(&VarName::from("PATH"));
        let force = prepared.inputs.force.unwrap_or_default();
        let options = ShardOptions {
            force: ForceMode::from(CacheForce::from(force)),
            settings: TurboSettings::from_environment(environment),
            path: BasePath(path),
        };
        let root = prepared.root.clone();
        Shard::run(root, &entry, Arc::new(setups.clone()), options).await
    }
}
