//! The tag an error refuses, and the name it likely meant.

use turboshard_plan::{PlanError, TaskKey};

use turboshard_config::{BorrowedName, NearestName};

/// A tag the planner refused.
pub(super) struct Refused {
    /// The task whose tags carry it.
    pub(super) task: TaskKey,
    /// The tag as turbo.json writes it, with its quotes.
    pub(super) literal: String,
    /// The closest known name.
    pub(super) near: Option<String>,
}

impl Refused {
    /// The tag `error` refuses, if it refuses one.
    pub(super) fn of(error: &PlanError) -> Option<Self> {
        let (task, tag, near) = match error {
            PlanError::UnknownCapability { name, task, known } => {
                let known = known.0.iter().map(|known| BorrowedName(&known.0));
                (task, format!("needs:{name}"), Self::near(&name.0, known))
            }
            PlanError::UnknownPool { name, task, pools } => {
                let pools = pools.0.iter().map(|pool| BorrowedName(&pool.0));
                (task, format!("pool:{name}"), Self::near(&name.0, pools))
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
    fn near<'a>(
        given: &str,
        known: impl Iterator<Item = BorrowedName<'a>>,
    ) -> Option<String> {
        NearestName::find_nearest(BorrowedName(given), known)
            .map(|word| String::from(word.0))
    }
}
