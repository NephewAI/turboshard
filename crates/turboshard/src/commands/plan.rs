//! `command: plan`: hash, ask the cache, plan the shards and report them.

mod archive;
mod error;
mod file;
mod gather;
mod github;
mod identity;
mod options;
mod output;
mod request;
pub(super) mod setups;
mod tag_site;
mod timing;

use std::io::{self, Write};

use eyre::WrapErr as _;
use turboshard_plan::{PlanRequest, ShardPlan};

use self::archive::PlanArchive;
pub use self::error::PlanFailure;
use self::file::{PlanFile, PlanHeader};
use self::gather::{ConcurrentResults, find_inputs};
use self::github::EventFile;
use self::options::{load_options, read_config};
use self::output::PlanReport;
use self::request::{ask_cache, build_request};
pub use self::setups::{LocatedSetupProblems, SetupProblems};
use self::tag_site::TagSites;
use self::timing::{PlanTimings, TimedStep};
use super::inputs::PlanInputs;
use super::{CheckoutWorkspace, FlagInput};
use crate::environment::ProcessEnvironment;
use crate::logging::ProgramVersions;
use turboshard_config::SelectedProfile;
use turboshard_setups::protocol::RunnerProtocol;

/// The plan command.
#[derive(Debug, Clone, Copy)]
pub struct PlanCommand;

impl PlanCommand {
    /// Plans into the runner's files and the process's log.
    pub async fn run_live(
        inputs: &PlanInputs,
        environment: &ProcessEnvironment,
    ) -> eyre::Result<()> {
        let mut protocol = environment
            .files
            .open_protocol()
            .wrap_err("couldn't open the runner's files")?;
        let mut log = io::stdout();
        Self::run_plan(inputs, environment, &mut protocol, &mut log)
            .await
            .wrap_err("couldn't plan")
    }

    /// Hashes, asks the cache, plans, then writes the outputs and plan.json.
    pub async fn run_plan<L: Write, F: Write>(
        inputs: &PlanInputs,
        environment: &ProcessEnvironment,
        protocol: &mut RunnerProtocol<L, F>,
        log: &mut impl Write,
    ) -> Result<(), PlanFailure> {
        let workspace = CheckoutWorkspace::from_checkout(environment)?;
        let loaded = read_config(inputs, &workspace)?;
        let event = EventFile::read(environment.run.event_path.as_deref());
        let run = inputs.pick_run(loaded.config.select.run);
        let options = load_options(&loaded, &event, environment, run);
        let selected =
            loaded.config.select_profile(&inputs.profile, inputs.max)?;
        let probes = &selected.probes;
        let hashing =
            find_inputs(environment, &workspace, &options, &event, probes);
        let found = Box::pin(hashing).await?;
        if inputs.verify == FlagInput::On {
            let root = workspace.turbo_root.clone();
            found.verify_and_log_walks(root, options, log).await?;
        }
        let planned =
            plan_found(inputs, environment, &selected, &found, &workspace)
                .await?;
        let (request, plan, timings) = planned;
        PlanReport::new(&plan, inputs.defer_to)
            .log_and_write_outputs(protocol, log)?;
        let versions = ProgramVersions::from_binary();
        let header = PlanHeader::new(&versions, inputs, &request, timings);
        let archive =
            PlanArchive::new(&workspace, found.cache, &environment.run)?;
        archive
            .write_plan_locally_and_cache(&PlanFile::new(header, &plan))
            .await
    }
}

/// Asks the cache and plans, naming the tag a refusal blames.
async fn plan_found(
    inputs: &PlanInputs,
    environment: &ProcessEnvironment,
    selected: &SelectedProfile<'_>,
    found: &ConcurrentResults,
    workspace: &CheckoutWorkspace,
) -> Result<(PlanRequest, ShardPlan, PlanTimings), PlanFailure> {
    let asked = TimedStep::run_and_time(ask_cache(found, inputs)).await;
    let workflow = &environment.run;
    let request =
        build_request(inputs, selected, workflow, found, asked.value)?;
    let planned = TimedStep::run_sync_and_time(|| request.plan_shards());
    let sites = TagSites::new(&workspace.root, &found.graph.packages);
    let plan = planned
        .value
        .map_err(|error| sites.blame_error_on_tag(error))?;
    Ok((
        request,
        plan,
        found
            .timings
            .with_query_and_plan_times(asked.took, planned.took),
    ))
}

#[cfg(test)]
mod tests;
