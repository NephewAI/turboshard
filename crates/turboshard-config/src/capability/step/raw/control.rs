//! The conversion of a step's `wait`, `wait-all` and `cancel` keys into a
//! control action.

use super::{ConfigError, ControlAction, RawStep};

impl RawStep {
    /// Names the keys that a control step cannot take, which are all but its
    /// `id`, `name` and `continue-on-error`.
    pub(super) fn list_keys_outside_control(&self) -> Vec<&'static str> {
        [
            ("if", self.condition.is_some()),
            ("with", !self.with.is_empty()),
            ("shell", self.shell.is_some()),
            ("env", !self.env.is_empty()),
            ("working-directory", self.working_directory.is_some()),
            ("timeout-minutes", self.timeout_minutes.is_some()),
            ("background", self.background.is_some()),
            ("parallel", self.parallel.is_some()),
        ]
        .into_iter()
        .filter_map(|(key, present)| present.then_some(key))
        .collect()
    }

    /// Builds the action of a step that waits for or cancels background steps,
    /// or `None` when the step has none of those keys.
    pub(super) fn take_control_action(
        &mut self,
    ) -> Option<Result<ControlAction, ConfigError>> {
        let control =
            (self.wait.take(), self.wait_all.take(), self.cancel.take());
        let action = match control {
            (None, None, None) => return None,
            (Some(wait), None, None) => ControlAction::Wait { wait },
            (None, Some(wait_all), None) => ControlAction::WaitAll { wait_all },
            (None, None, Some(cancel)) => ControlAction::Cancel { cancel },
            _ => return Some(Err(ConfigError::SeveralControlKeys)),
        };
        let stray = self.list_keys_outside_control();
        let exclusive = self.uses.is_none() && self.run.is_none();
        Some(match (stray.first(), exclusive) {
            (_, false) => Err(ConfigError::ControlWithWork),
            (Some(key), true) => Err(ConfigError::StepKeyRefused {
                key: (*key).to_owned(),
                step: "wait`, `wait-all` or `cancel",
            }),
            (None, true) => Ok(action),
        })
    }
}
