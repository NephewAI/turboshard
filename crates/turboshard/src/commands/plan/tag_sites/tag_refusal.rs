//! The tag an error refuses, and the name it likely meant.

use turboshard_plan::{PlanError, TaskKey};

use turboshard_config::MisspeltName;

/// A tag the planner refused.
pub(super) struct TagRefusal {
    /// The task whose tags carry it.
    pub(super) task: TaskKey,
    /// The tag as turbo.json writes it, with its quotes.
    pub(super) literal: String,
    /// The closest known name.
    pub(super) near: Option<String>,
}

impl TagRefusal {
    /// The tag `error` refuses, if it refuses one.
    pub(super) fn from_plan_error(error: &PlanError) -> Option<Self> {
        let (task, tag, near) = match error {
            PlanError::UnknownCapability { name, task, known } => {
                let known = known.0.iter().map(|known| known.0.as_str());
                (
                    task,
                    format!("needs:{name}"),
                    Self::find_closest_known_name(&name.0, known),
                )
            }
            PlanError::UnknownPool { name, task, pools } => {
                let pools = pools.0.iter().map(|pool| pool.0.as_str());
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
            literal: format!("\"{tag}\""),
            near,
        })
    }

    /// The known name closest to `given`.
    fn find_closest_known_name<'a>(
        given: &str,
        known: impl Iterator<Item = &'a str>,
    ) -> Option<String> {
        MisspeltName(given).find_closest(known).map(String::from)
    }
}
