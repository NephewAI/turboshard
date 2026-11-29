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

use self::archive::Archive;
pub use self::error::PlanFailure;
use self::file::{Header, PlanFile};
use self::gather::{Found, find_inputs};
use self::github::EventFile;
use self::options::{load_options, read_config};
use self::output::Report;
use self::request::{ask_cache, build_request};
pub use self::setups::{Located, SetupProblems};
use self::tag_site::TagSites;
use self::timing::{Timed, Timings};
use super::inputs::PlanInputs;
use super::{Switch, Workspace};
use crate::environment::ProcessEnvironment;
use crate::logging::Versions;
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
        let workspace = Workspace::of(environment)?;
        let loaded = read_config(inputs, &workspace)?;
        let event = EventFile::read(environment.run.event_path.as_deref());
        let options = load_options(&loaded, &event, environment);
        let selected =
            loaded.config.select_profile(&inputs.profile, inputs.max)?;
        let probes = &selected.probes;
        let hashing =
            find_inputs(environment, &workspace, &options, &event, probes);
        let found = Box::pin(hashing).await?;
        if inputs.verify == Switch::On {
            let root = workspace.turbo_root.clone();
            found.graph.graph.verify_walks(root, options).await?;
        }
        let planned =
            plan_found(inputs, environment, &selected, &found, &workspace)
                .await?;
        let (request, plan, timings) = planned;
        Report::new(&plan, inputs.defer_to).emit(protocol, log)?;
        let versions = Versions::current();
        let header = Header::new(&versions, inputs, &request, timings);
        let archive = Archive::new(&workspace, found.cache, &environment.run)?;
        archive.store(&PlanFile::new(header, &plan)).await
    }
}

/// Asks the cache and plans, naming the tag a refusal blames.
async fn plan_found(
    inputs: &PlanInputs,
    environment: &ProcessEnvironment,
    selected: &SelectedProfile<'_>,
    found: &Found,
    workspace: &Workspace,
) -> Result<(PlanRequest, ShardPlan, Timings), PlanFailure> {
    let asked = Timed::of(ask_cache(found, inputs)).await;
    let workflow = &environment.run;
    let request =
        build_request(inputs, selected, workflow, found, asked.value)?;
    let planned = Timed::now(|| request.plan_shards());
    let sites = TagSites::new(&workspace.root, &found.graph.packages);
    let plan = planned.value.map_err(|error| sites.blame(error))?;
    Ok((request, plan, found.timings.after(asked.took, planned.took)))
}

#[cfg(test)]
mod tests;
