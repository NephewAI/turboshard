//! The config as seen through one profile, which is what the planner and the
//! fleet probes take.

use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use crate::model::capacity::RunnerCapacity;
use crate::model::overlay::TaskOverlay;
use turboshard_plan::{
    BatchRules, CapabilitySet, EnvOverlay, EnvTemplates, FailureRates,
    FailureThreshold, JobGroup, MaxRunners, OverlayMap, OverlayName, PlanError,
    PoolName, RunContext, SelectSettings, ShardIndex, ShardProfile,
    SparseCheckout, TaskRam, TemplateContext, TemplateVars, UnitRules,
    WeightRules,
};

mod choice;
mod runner_groups;

pub use runner_groups::{GroupChoice, GroupChoiceError, RunnerGroups};

/// # Selected Profile
///
/// The parts of the config that the planner reads for one profile, namely its
/// pools, capabilities, rules and fleet probes.
#[derive(Debug, Clone, PartialEq)]
pub struct SelectedProfile<'a> {
    /// The pools of the profile, in the order the config lists them.
    pub pools: Vec<turboshard_plan::RunnerPool>,
    /// The capabilities a task can need, by name.
    pub capabilities: CapabilitySet,
    /// The settings that choose which planned tasks stay in the run.
    pub selection: SelectSettings,
    /// Fallback durations for tasks that turbo has no recorded duration for.
    pub weights: &'a WeightRules,
    /// The tasks that run in batches, by name.
    pub batch: &'a BatchRules,
    /// The chance that each task fails, which decides the tasks that start
    /// first.
    pub failure_rates: &'a FailureRates,
    /// The cost per failure under which a task starts first.
    pub failure_threshold: FailureThreshold,
    /// The memory that each task needs; `None` means no task waits for memory.
    pub task_ram: Option<&'a TaskRam>,
    /// The rules that group tasks into the same shard.
    pub units: UnitRules,
    /// The sparse-checkout rules; `None` leaves every shard with a full
    /// checkout.
    pub sparse: Option<&'a SparseCheckout>,
    /// The environment variable templates that every task in a shard receives.
    pub env: &'a EnvTemplates,
    /// The most runners one run may start, from the action input or else the
    /// config; `None` means no limit was set.
    pub max: Option<MaxRunners>,
    /// The least planned work that each runner should get, from the config's
    /// `min-shard-seconds`; zero sets no minimum.
    pub min_shard_work: Duration,
    /// The time that each shard should finish within, from the config's
    /// `wall-target-seconds`; `None` means shards are packed evenly.
    pub wall_target: Option<Duration>,
    /// The fixed fleets of the profile, which the action probes before
    /// planning.
    pub probes: Vec<FleetProbe<'a>>,
    /// The overlays as the file writes them, where an `except` may still be a
    /// template.
    overlays: &'a BTreeMap<OverlayName, TaskOverlay>,
}

impl SelectedProfile<'_> {
    /// # Render Overlays
    ///
    /// Returns the overlays with each `except` template filled in from the run
    /// and its `vars` input.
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

/// # Fleet Probe
///
/// A fixed fleet whose free runners the action counts through GitHub before
/// planning.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FleetProbe<'a> {
    /// The name of the pool that the fleet backs.
    pub pool: &'a PoolName,
    /// The probe settings that say how to count the fleet's free runners.
    pub capacity: &'a RunnerCapacity,
}

#[cfg(test)]
mod profile_tests;
