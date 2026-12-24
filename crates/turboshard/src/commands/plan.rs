//! The `plan` command, which hashes the graph, asks the cache and GitHub, plans
//! the shards and reports them.

mod file;
mod github;
mod hooks;
mod observations;
mod options;
mod phase_timer;
mod plan_run;
mod report;
mod request;
pub(super) mod setups;
mod tag_sites;
mod traces;

use std::io::{self, Write};

use self::hooks::PlanHooks;
use self::options::{ReadConfig, read_config};
use self::plan_run::{PlanOutput, PlanRun};
pub use self::setups::LocatedCheckErrors;
use super::CheckoutWorkspace;
use super::inputs::PlanInputs;
use crate::environment::ProcessEnvironment;
use eyre::WrapErr as _;
use turboshard_setups::ConditionStatus;
use turboshard_setups::protocol::RunnerProtocol;

impl PlanInputs {
    /// # Run Live Plan
    ///
    /// Plans with the real runner files and standard output as the log.
    pub async fn run_live(
        &self,
        environment: &ProcessEnvironment,
    ) -> eyre::Result<()> {
        let mut protocol = environment
            .files
            .open_protocol()
            .wrap_err("couldn't open the runner's files")?;
        let mut log = io::stdout();
        self.run_plan(environment, &mut protocol, &mut log).await
    }

    /// # Run Plan
    ///
    /// Loads the config and graph, hashes tasks, asks the cache and GitHub
    /// which tasks need to run, and plans the shards, while the config's plan
    /// hooks run beside it. It then writes the action outputs, the log report
    /// and `plan.json` to the cache, and runs the hooks' post steps.
    pub async fn run_plan<L: Write, F: Write>(
        &self,
        environment: &ProcessEnvironment,
        protocol: &mut RunnerProtocol<L, F>,
        log: &mut impl Write,
    ) -> eyre::Result<()> {
        let workspace = CheckoutWorkspace::try_from(environment)?;
        let ReadConfig { loaded, hooks } =
            read_config(self, &workspace, environment)?;
        let started = PlanHooks::start(
            &hooks,
            &loaded.config.plan_hooks,
            environment,
            self,
            &workspace,
        )?;
        let mut out = PlanOutput { protocol, log };
        let planned = async {
            let run =
                PlanRun::new(self, environment, &workspace, &loaded, &started)?;
            run.plan_and_write(&mut out).await
        };
        let planned = planned.await;
        let status = planned
            .as_ref()
            .map_or(ConditionStatus::Failure, |()| ConditionStatus::Success);
        started.finish_posts(status).await;
        planned
    }
}

#[cfg(test)]
mod plan_tests;
