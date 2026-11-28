//! The tag an error refuses, and the name it likely meant.

use turboshard_plan::{PlanError, TaskKey};

use crate::actions::protocol::Message;
use crate::config::{Nearest, Word};

/// A tag the planner refused.
pub(super) struct Refused {
    /// The task whose tags carry it.
    pub(super) task: TaskKey,
    /// The tag as turbo.json writes it, with its quotes.
    pub(super) literal: String,
    /// The closest known name.
    pub(super) near: Option<Message>,
}

impl Refused {
    /// The tag `error` refuses, if it refuses one.
    pub(super) fn of(error: &PlanError) -> Option<Self> {
        let (task, tag, near) = match error {
            PlanError::UnknownCapability { name, task, known } => {
                let known = known.0.iter().map(|known| Word(&known.0));
                (task, format!("needs:{name}"), Self::near(&name.0, known))
            }
            PlanError::UnknownPool { name, task, pools } => {
                let pools = pools.0.iter().map(|pool| Word(&pool.0));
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
        known: impl Iterator<Item = Word<'a>>,
    ) -> Option<Message> {
        Nearest::of(Word(given), known).map(|word| Message::from(word.0))
    }
}
