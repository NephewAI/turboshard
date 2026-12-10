//! The conversion of a step's `parallel` key into a group of work steps.

use super::{ConfigError, ParallelStep, RawStep, WorkStep};

impl RawStep {
    /// Names the keys that a `parallel` step cannot take, which is every key.
    fn list_keys_beside_parallel(&self) -> Vec<&'static str> {
        [
            ("id", self.id.is_some()),
            ("name", self.name.is_some()),
            ("continue-on-error", self.continue_on_error.is_some()),
            ("uses", self.uses.is_some()),
            ("run", self.run.is_some()),
            ("wait", self.wait.is_some()),
            ("wait-all", self.wait_all.is_some()),
            ("cancel", self.cancel.is_some()),
        ]
        .into_iter()
        .filter_map(|(key, present)| present.then_some(key))
        .chain(self.list_keys_outside_control())
        .collect()
    }

    /// Builds a step of a group, which must be a `run` or `uses` step.
    fn into_group_item(mut self) -> Result<WorkStep, ConfigError> {
        if self.parallel.is_some() || self.take_control_action().is_some() {
            return Err(ConfigError::ParallelItem);
        }
        self.into_work_step().map(|step| *step)
    }

    /// Builds the group of a step with `parallel`, or `None` when the step has
    /// no such key.
    pub(super) fn take_parallel_step(
        &mut self,
    ) -> Option<Result<ParallelStep, ConfigError>> {
        let items = self.parallel.take()?;
        let stray = self.list_keys_beside_parallel();
        Some(match stray.first() {
            Some(key) => Err(ConfigError::StepKeyRefused {
                key: (*key).to_owned(),
                step: "parallel",
            }),
            None => items
                .into_iter()
                .map(RawStep::into_group_item)
                .collect::<Result<Vec<_>, _>>()
                .map(|parallel| ParallelStep { parallel }),
        })
    }
}
