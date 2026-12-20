//! The steps of a plan that read the run's inputs and plan the shards from
//! them.

use super::{Observed, PlanRun};
use crate::commands::plan::github::PlanLookups;
use crate::commands::plan::github::hash_and_look_up;
use crate::commands::plan::observations::PlanObservations;
use crate::commands::plan::phase_timer::PhaseTimer;
use crate::commands::plan::request::build_request;
use crate::commands::plan::tag_sites::TagSites;
use crate::commands::plan::traces::TraceOutcome;
use turboshard_plan::ShardPlan;
use turboshard_turbo::LoadedGraph;

impl PlanRun<'_> {
    /// Hashes the graph while GitHub and the cache are asked, then asks the
    /// cache about the hashes.
    pub(super) async fn observe(&self) -> eyre::Result<Observed> {
        let lookups = self.build_lookups();
        let looking = hash_and_look_up(
            self.environment,
            self.workspace,
            &self.options,
            &lookups,
        );
        let (graph, mut github) = Box::pin(looking).await?;
        let candidates = std::mem::take(&mut github.candidates);
        let mut facts = github.into_observations(&graph.graph);
        let traces = PhaseTimer::time_work("matched the traces", || {
            TraceOutcome::find_matches(
                self.skip,
                &self.workspace.root,
                &graph,
                &facts.cache,
                &candidates,
            )
        });
        facts.traces = traces.to_matches();
        Ok(Observed {
            graph,
            facts,
            traces,
        })
    }

    /// Gathers the questions the plan asks GitHub and the cache.
    pub(super) fn build_lookups(&self) -> PlanLookups<'_> {
        PlanLookups::new(
            &self.event,
            &self.selected.probes,
            self.hooks,
            self.skip,
        )
    }

    /// Plans the shards of the observed tasks.
    pub(super) fn plan_tasks(
        &self,
        graph: &LoadedGraph,
        facts: PlanObservations,
    ) -> eyre::Result<ShardPlan> {
        let request = build_request(
            self.inputs,
            &self.selected,
            &self.environment.run,
            graph,
            facts,
        )?;
        let sites = TagSites::new(&self.workspace.root, &graph.packages.dirs);
        PhaseTimer::time_work("planned the shards", || {
            sites.plan_or_blame_tag(&request, self.environment)
        })
    }
}
