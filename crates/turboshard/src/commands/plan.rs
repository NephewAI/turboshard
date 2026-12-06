//! `command: plan`: hash, ask the cache, plan the shards and report them.

mod command_error;
mod config_options;
mod github;
mod github_view;
mod plan_file;
mod plan_observations;
mod plan_report;
mod plan_request;
pub(super) mod setups;
mod tag_sites;

use std::io::{self, Write};

pub use self::command_error::PlanCommandError;
use self::config_options::{load_options, read_config};
use self::github::EventFile;
use self::github_view::hash_and_look_up;
use self::plan_file::store_plan_in_cache;
use self::plan_report::PlanReport;
use self::plan_request::build_request;
pub use self::setups::{LocatedCheckError, LocatedCheckErrors};
use self::tag_sites::TagSites;
use super::command_inputs::PlanInputs;
use super::CheckoutWorkspace;
use crate::diagnostic_report::DiagnosticReport;
use crate::environment::ProcessEnvironment;
use eyre::WrapErr as _;
use turboshard_plan::CacheForce;
use turboshard_setups::protocol::RunnerProtocol;
use turboshard_turbo::graph::{GraphError, LoadOptions, LoadedGraph};

/// What `verify` logs when turbo's stock walk hashes every task alike.
const WALKS_AGREE: &str =
    "verify: turbo's stock walk agrees on every task hash";

impl PlanInputs {
    /// Plans into the runner's files and the process's log.
    pub async fn run_live(
        &self,
        environment: &ProcessEnvironment,
    ) -> eyre::Result<()> {
        let mut protocol = environment
            .files
            .open_protocol()
            .wrap_err("couldn't open the runner's files")?;
        let mut log = io::stdout();
        self.run_plan(environment, &mut protocol, &mut log)
            .await
            .map_err(|error| {
                DiagnosticReport::build_failure_report(
                    &error,
                    environment.no_color,
                )
            })
    }

    /// Hashes with turbo's stock walk too when `verify` is on, and logs a pass.
    async fn verify_walks_if_asked(
        &self,
        graph: &LoadedGraph,
        workspace: &CheckoutWorkspace,
        options: LoadOptions,
        log: &mut impl Write,
    ) -> Result<(), GraphError> {
        if self.verify == CacheForce::On {
            let root = workspace.turbo_root.clone();
            graph.graph.verify_walks(root, options).await?;
            writeln!(log, "{WALKS_AGREE}").ok();
        }
        Ok(())
    }

    /// Hashes, asks the cache, plans, then writes the outputs and plan.json.
    pub async fn run_plan<L: Write, F: Write>(
        &self,
        environment: &ProcessEnvironment,
        protocol: &mut RunnerProtocol<L, F>,
        log: &mut impl Write,
    ) -> Result<(), PlanCommandError> {
        let workspace = CheckoutWorkspace::try_from(environment)?;
        let loaded = read_config(self, &workspace)?;
        let event =
            EventFile::read_event_file(environment.run.event_path.as_deref());
        let run = self.scope.unwrap_or(loaded.config.select.run);
        let staging = workspace.temp.clone();
        let options = load_options(&loaded, &event, environment, run, staging);
        let selected = loaded.config.select_profile(&self.profile, self.max)?;
        let probes = &selected.probes;
        let hashing =
            hash_and_look_up(environment, &workspace, &options, &event, probes);
        let (graph, github) = Box::pin(hashing).await?;
        self.verify_walks_if_asked(&graph, &workspace, options, log)
            .await?;
        let observed = github.observe_cache(&graph, self.defer_to).await;
        let workflow = &environment.run;
        let request =
            build_request(self, &selected, workflow, &graph.graph, observed)?;
        let sites = TagSites::new(&workspace.root, &graph.packages);
        let plan = sites.plan_or_blame_tag(&request)?;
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
mod tests;
