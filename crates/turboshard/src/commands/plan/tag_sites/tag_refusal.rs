//! The tag that a plan error refuses and the known name it most likely meant.

use turboshard_plan::{PlanError, TaskKey};

use turboshard_config::MisspeltName;

/// A tag the planner refused, with the task that carries it and a spelling
/// suggestion.
pub(super) struct TagRefusal {
    /// The task whose tags carry the refused tag.
    pub(super) task: TaskKey,
    /// The tag as `turbo.json` writes it, without quotes.
    pub(super) tag: String,
    /// The closest known name, or `None` when no name is close.
    pub(super) near: Option<String>,
}

impl TagRefusal {
    /// Reads the refused tag from `error`, or returns `None` when the error is
    /// not about a tag.
    pub(super) fn from_plan_error(error: &PlanError) -> Option<Self> {
        let (task, tag, near) = match error {
            PlanError::UnknownCapability { name, task, known } => {
                let known = known.iter().map(|known| known.0.as_str());
                (
                    task,
                    format!("needs:{name}"),
                    Self::find_closest_known_name(&name.0, known),
                )
            }
            PlanError::UnknownPool { name, task, pools } => {
                let pools = pools.iter().map(|pool| pool.0.as_str());
                (
                    task,
                    format!("pool:{name}"),
                    Self::find_closest_known_name(&name.0, pools),
                )
            }
            PlanError::UnknownOverlay { name, task } => {
                (task, format!("env:{name}"), None)
            }
            _ => return None,
        };
        Some(Self {
            task: task.clone(),
            tag,
            near,
        })
    }

    /// Finds the known name closest to `given`.
    fn find_closest_known_name<'a>(
        given: &str,
        known: impl Iterator<Item = &'a str>,
    ) -> Option<String> {
        MisspeltName(given).find_closest(known).map(String::from)
    }
}
