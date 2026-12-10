//! This module turns a `parallel` group into background steps followed by a
//! wait for exactly those steps.

use github_actions_models::workflow::job::{ParallelStep, Step as JobStep};
use turboshard_config::StepId;

use super::{ControlWork, GENERATED_ID_PREFIX, StepMode, StepSpec, StepWork};
use crate::InvalidSetupError;

impl StepSpec {
    /// Builds the specs of a step of the config's `steps:`: a `parallel` group
    /// becomes its steps as background steps, then a wait for exactly those
    /// steps. `place` tells the groups of a setup apart.
    pub(crate) fn expand_job(
        step: &JobStep,
        place: usize,
    ) -> Vec<Result<Self, InvalidSetupError>> {
        let JobStep::Parallel { parallel } = step else {
            return vec![Self::from_job(step)];
        };
        let specs: Vec<_> = parallel
            .iter()
            .enumerate()
            .map(|(n, item)| Self::from_group_item(item, place, n))
            .collect();
        let ids = specs
            .iter()
            .filter_map(|spec| spec.as_ref().ok()?.id.clone())
            .collect();
        let wait = Self::from_control(
            None,
            None,
            StepWork::Control(ControlWork::Wait { ids }),
        );
        specs.into_iter().chain([Ok(wait)]).collect()
    }

    /// Builds the spec of the `n`th step of a group, which runs in the
    /// background under an id of its own when it has none.
    fn from_group_item(
        item: &ParallelStep,
        place: usize,
        n: usize,
    ) -> Result<Self, InvalidSetupError> {
        let mut spec = match item {
            ParallelStep::Run(run) => Self::from_run(run),
            ParallelStep::Uses(uses) => Self::from_uses(uses),
        }?;
        spec.mode = StepMode::Background;
        let generated = format!("{GENERATED_ID_PREFIX}parallel{place}_{n}");
        spec.id
            .get_or_insert_with(|| StepId::from(generated.as_str()));
        Ok(spec)
    }
}
