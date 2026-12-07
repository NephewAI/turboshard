//! A config, for one profile: what the planner and the fleet probes take.

use std::collections::{BTreeMap, BTreeSet};

use crate::model::capacity::RunnerCapacity;
use crate::model::overlay::TaskOverlay;
use turboshard_plan::{
    CapabilitySet, EnvOverlay, EnvTemplates, JobGroup, MaxRunners, OverlayMap,
    OverlayName, PlanError, PoolName, RunContext, SelectSettings, ShardIndex,
    ShardProfile, TagRules, TemplateContext, TemplateVars, UnitRules,
    WeightRules,
};

mod choice;

/// What the planner takes from the config, for one profile.
#[derive(Debug, Clone, PartialEq)]
pub struct SelectedProfile<'a> {
    /// The profile's pools, in config order.
    pub pools: Vec<turboshard_plan::RunnerPool>,
    /// What a task can need.
    pub capabilities: CapabilitySet,
    /// Which tasks stay.
    pub selection: SelectSettings,
    /// Durations for tasks the remote cache has none for.
    pub weights: &'a WeightRules,
    /// Tags the config adds to tasks, for the run side to apply too.
    pub tags: &'a TagRules,
    /// Which tasks share a shard.
    pub units: UnitRules,
    /// Environment for every task in a shard.
    pub env: &'a EnvTemplates,
    /// The most runners one run starts, the input's or the config's.
    pub max: Option<MaxRunners>,
    /// The profile's fixed fleets.
    pub probes: Vec<FleetProbe<'a>>,
    /// Overlays as written, their `except` possibly still a template.
    overlays: &'a BTreeMap<OverlayName, TaskOverlay>,
}

impl SelectedProfile<'_> {
    /// The overlays, each `except` template filled from the run and its `vars`.
    ///
    /// # Examples
    ///
    /// ```
    /// use turboshard_config::LoadedConfig;
    /// use turboshard_plan::{ProfileName, RunContext, TemplateVars};
    ///
    /// let yaml = "tasks: [build]\n\
    ///             pools: { a: { runs-on: x } }\n\
    ///             overlays: { n: { except: '{skip}' } }\n";
    /// let loaded =
    ///     LoadedConfig::parse_config_text("c.yml", yaml).unwrap();
    /// let default = ProfileName::from("default");
    /// let selected = loaded.config.select_profile(&default, None).unwrap();
    /// // `skip` is a user variable, so it must come in `vars`.
    /// let run = RunContext::default();
    /// assert!(selected.render_overlays(&TemplateVars::new(), &run).is_err());
    /// ```
    pub fn render_overlays(
        &self,
        vars: &TemplateVars,
        run: &RunContext,
    ) -> Result<OverlayMap, PlanError> {
        let group = JobGroup::default();
        let pool = PoolName::default();
        let profile = ShardProfile::default();
        let (needs, has) = (BTreeSet::new(), Vec::new());
        let context = TemplateContext {
            run,
            vars,
            group: &group,
            pool: &pool,
            index: ShardIndex(1),
            profile: &profile,
            needs: &needs,
            has: &has,
        };
        self.overlays
            .iter()
            .map(|(name, overlay)| {
                let except = overlay.except.collect_task_ids(&context)?;
                Ok((
                    name.clone(),
                    EnvOverlay {
                        when: overlay.when.clone(),
                        except,
                        set: overlay.set.clone(),
                    },
                ))
            })
            .collect()
    }
}

/// A fixed fleet to probe before planning.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FleetProbe<'a> {
    /// The pool.
    pub pool: &'a PoolName,
    /// How it is counted.
    pub capacity: &'a RunnerCapacity,
}

#[cfg(test)]
mod tests;
