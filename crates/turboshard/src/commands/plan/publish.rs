//! Reporting a finished plan: the outputs, the summary and plan.json.

use std::io::Write;

use turboshard_plan::{PlanRequest, ShardPlan};

use super::archive::Archive;
use super::error::PlanFailure;
use super::file::{Header, PlanFile};
use super::gather::Gathered;
use super::output::{Deferred, Report};
use super::planning::Planning;
use crate::logging::Versions;
use turboshard_setups::protocol::Protocol;

/// A finished plan with what it was made from.
pub(super) struct Planned {
    /// What the concurrent steps found, with the timings.
    pub(super) gathered: Gathered,
    /// What the planner was given.
    pub(super) request: PlanRequest,
    /// What it decided.
    pub(super) plan: ShardPlan,
}

impl Planning<'_> {
    /// Writes the outputs, summary and explanations, then stores plan.json.
    pub(super) async fn publish<L: Write, F: Write>(
        &self,
        planned: &Planned,
        protocol: &mut Protocol<L, F>,
        log: &mut impl Write,
    ) -> Result<(), PlanFailure> {
        let deferred = match self.inputs.defer_to {
            Some(_) => Deferred::To,
            None => Deferred::Nobody,
        };
        let report = Report {
            plan: &planned.plan,
            deferred,
        };
        report.explain(log);
        report.write(protocol)?;
        let versions = Versions::current();
        let cache = planned.gathered.graph.cache.clone();
        let archive = Archive {
            workspace: self.workspace.clone(),
            cache: cache.staged_in(self.staging()),
            key: Archive::key_of(&self.environment.run),
        };
        archive.store(&self.file(planned, &versions)).await
    }

    /// The plan under its header.
    fn file<'p>(
        &'p self,
        planned: &'p Planned,
        versions: &'p Versions,
    ) -> PlanFile<'p> {
        let request = &planned.request;
        let header = Header {
            versions,
            run: &request.run,
            profile: &self.inputs.profile,
            max: self.inputs.max,
            force: request.force,
            vars: &request.vars,
            timings: planned.gathered.timings,
        };
        PlanFile::new(header, &planned.plan)
    }
}
