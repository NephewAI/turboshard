//! A plan's checkout and config, and the steps from hashing to a finished plan.

use std::io::Write;
use std::path::PathBuf;

use turboshard_turbo::AbsoluteSystemPathBuf;

use super::config_file::ConfigFile;
use super::draft::Draft;
use super::error::PlanFailure;
use super::evidence::Evidence;
use super::gather::{Gathered, Gathering};
use super::github::EventFile;
use super::publish::Planned;
use super::setups::Recipes;
use super::tag_site::TagSites;
use super::timing::Timed;
use crate::commands::{PlanInputs, Switch};
use crate::environment::Environment;
use turboshard_config::{LoadedConfig, SelectedProfile};
use turboshard_setups::protocol::Protocol;
use turboshard_turbo::version::Version;

/// A plan's checkout and its config, read before anything hashes.
pub(super) struct Planning<'a> {
    /// The command's inputs.
    pub(super) inputs: &'a PlanInputs,
    /// The environment.
    pub(super) environment: &'a Environment,
    /// The checkout.
    pub(super) workspace: PathBuf,
    /// The checkout as turbo takes it.
    pub(super) root: AbsoluteSystemPathBuf,
    /// The config.
    pub(super) loaded: LoadedConfig,
    /// The event that started the run.
    pub(super) event: EventFile,
}

impl<'a> Planning<'a> {
    /// Reads the config and checks everything that needs no hashing.
    pub(super) fn start(
        inputs: &'a PlanInputs,
        environment: &'a Environment,
    ) -> Result<Self, PlanFailure> {
        let workspace = environment
            .run
            .workspace
            .clone()
            .ok_or(PlanFailure::NoWorkspace)?;
        let root = AbsoluteSystemPathBuf::try_from(workspace.as_path())?;
        let loaded = ConfigFile::load(inputs, &workspace)?;
        ConfigFile::check_vars(inputs, &loaded)?;
        Version::check(&root)?;
        Recipes::check(&loaded, &workspace)?;
        let event = EventFile::read(environment.run.event_path.as_deref());
        Ok(Self {
            inputs,
            environment,
            workspace,
            root,
            loaded,
            event,
        })
    }

    /// Hashes, asks the cache, plans, and reports.
    pub(super) async fn execute<L: Write, F: Write>(
        self,
        protocol: &mut Protocol<L, F>,
        log: &mut impl Write,
    ) -> Result<(), PlanFailure> {
        let selected = self
            .loaded
            .config
            .select(&self.inputs.profile, self.inputs.max)?;
        let gathering = Gathering {
            environment: self.environment,
            event: &self.event,
            root: &self.root,
            options: self.options(),
            probes: &selected.probes,
            staging: self.staging(),
        };
        let gathered = Box::pin(gathering.run()).await?;
        self.verify(&gathered).await?;
        let planned = self.decide(gathered, &selected).await?;
        self.publish(&planned, protocol, log).await
    }

    /// Asks the cache, then plans.
    async fn decide(
        &self,
        mut gathered: Gathered,
        selected: &SelectedProfile<'_>,
    ) -> Result<Planned, PlanFailure> {
        let defer_to = self.inputs.defer_to;
        let asked = Evidence::ask(&gathered, defer_to, self.staging()).await;
        gathered.timings.cache = asked.took;
        let draft = Draft {
            inputs: self.inputs,
            selected,
            workflow: &self.environment.run,
            gathered: &gathered,
            evidence: asked.value,
        };
        let request = draft.request()?;
        let planned = Timed::now(|| request.plan_shards());
        gathered.timings.plan = planned.took;
        let sites = TagSites::new(&self.workspace, &gathered.graph.packages);
        let plan = planned.value.map_err(|error| sites.blame(error))?;
        Ok(Planned {
            gathered,
            request,
            plan,
        })
    }

    /// Hashes with turbo's stock walk too, and fails on any difference.
    async fn verify(&self, gathered: &Gathered) -> Result<(), PlanFailure> {
        if self.inputs.verify == Switch::On {
            let graph = &gathered.graph.graph;
            graph.verify(self.root.clone(), self.options()).await?;
        }
        Ok(())
    }
}
