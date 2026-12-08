//! The `plan` command, which hashes the graph, asks the cache and GitHub, plans
//! the shards and reports them.

mod file;
mod github;
mod observations;
mod options;
mod report;
mod request;
pub(super) mod setups;
mod tag_sites;

use std::io::{self, Write};

use self::file::store_plan_in_cache;
use self::github::EventFile;
use self::github::{PlanLookups, hash_and_look_up};
use self::options::{load_options, pick_profile, read_config};
use self::report::PlanReport;
use self::request::build_request;
pub use self::setups::LocatedCheckErrors;
use self::tag_sites::TagSites;
use super::CheckoutWorkspace;
use super::inputs::{PlanInputs, VerifyWalks};
use crate::environment::ProcessEnvironment;
use eyre::WrapErr as _;
use turboshard_setups::protocol::RunnerProtocol;
use turboshard_turbo::{LoadOptions, LoadedGraph};

/// The log line that `verify` writes when the stock turbo walk produces the
/// same hash for every task.
const WALKS_AGREE: &str =
    "verify: turbo's stock walk agrees on every task hash";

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

    /// Hashes with the stock turbo walk too when `verify` is on, and logs when
    /// both walks agree.
    async fn verify_walks_if_asked(
        &self,
        graph: &LoadedGraph,
        workspace: &CheckoutWorkspace,
        options: LoadOptions,
        log: &mut impl Write,
    ) -> eyre::Result<()> {
        if self.verify == VerifyWalks::Check {
            let root = workspace.turbo_root.clone();
            graph.graph.verify_walks(root, options).await?;
            writeln!(log, "{WALKS_AGREE}").ok();
        }
        Ok(())
    }

    /// # Run Plan
    ///
    /// Loads the config and graph, hashes tasks, asks the cache and GitHub
    /// which tasks need to run, and plans the shards. It then writes the action
    /// outputs, the log report and `plan.json` to the cache.
    pub async fn run_plan<L: Write, F: Write>(
        &self,
        environment: &ProcessEnvironment,
        protocol: &mut RunnerProtocol<L, F>,
        log: &mut impl Write,
    ) -> eyre::Result<()> {
        let workspace = CheckoutWorkspace::try_from(environment)?;
        let loaded = read_config(self, &workspace, environment)?;
        let event =
            EventFile::read_event_file(environment.run.event_path.as_deref());
        let run = self.scope.unwrap_or(loaded.config.select.run);
        let staging = workspace.temp.clone();
        let options = load_options(&loaded, &event, environment, run, staging);
        let selected = pick_profile(self, &loaded, environment)?;
        let lookups = PlanLookups::new(&event, &selected.probes, self.defer_to);
        let hashing =
            hash_and_look_up(environment, &workspace, &options, &lookups);
        let (graph, github) = Box::pin(hashing).await?;
        self.verify_walks_if_asked(&graph, &workspace, options, log)
            .await?;
        let observed = github.observe_cache(&graph).await;
        let workflow = &environment.run;
        let request =
            build_request(self, &selected, workflow, &graph.graph, observed)?;
        let sites = TagSites::new(&workspace.root, &graph.packages);
        let plan = sites.plan_or_blame_tag(&request, environment)?;
        PlanReport {
            plan: &plan,
            defer_to: self.defer_to,
        }
        .log_and_write_outputs(protocol, log)?;
        let key = environment.run_key()?;
        store_plan_in_cache(&graph.cache, &key, &plan).await;
        Ok(())
    }
}

#[cfg(test)]
mod plan_tests;
