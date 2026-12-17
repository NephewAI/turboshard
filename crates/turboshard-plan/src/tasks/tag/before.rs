//! The errors that a `before:` tag can raise.

use itertools::Itertools;

use crate::names::CapName;
use crate::tasks::input::TaskKey;

/// # Before Tag Error
///
/// Why a `before:<capability>` tag cannot hold: the capability is unknown, it
/// is a `before-tasks` setup, or the tagged task waits for the setup.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum BeforeTagError {
    /// The tag names a capability that the config does not define.
    #[error(
        "unknown capability `{name}` in tag `before:{name}` on {task}; \
         known capabilities: {}. \
         Fix the tag, or add it under `capabilities`",
        .known.iter().join(", ")
    )]
    Unknown {
        /// The capability name written in the tag.
        name: CapName,
        /// The task whose tags contain the unknown name.
        task: TaskKey,
        /// Every capability name the config defines.
        known: Vec<CapName>,
    },
    /// The tag names a `before-tasks` setup, which finishes before any task
    /// starts.
    #[error(
        "{task} is tagged `before:{capability}`, but `{capability}` is a \
         `before-tasks` setup, which finishes before any task starts. Remove \
         the tag, or remove `{capability}` from `before-tasks`"
    )]
    OnBeforeTasksSetup {
        /// The task tagged `before:`.
        task: TaskKey,
        /// The `before-tasks` capability that the tag names.
        capability: CapName,
    },
    /// The tagged task needs the capability itself, or depends on a task that
    /// does, so the setup and the task wait for each other.
    #[error(
        "deadlock: {task} is tagged `before:{capability}` but needs \
         `{capability}` through {}; the setup waits for the task and the task \
         waits for the setup. Remove the `before:` tag or the `needs:` tag",
        .chain.iter().join(" -> ")
    )]
    Deadlock {
        /// The task tagged `before:`.
        task: TaskKey,
        /// The capability that the tag and a need name.
        capability: CapName,
        /// The tasks from the tagged one to the one that needs the capability,
        /// each depending on the next; a single task means it needs it itself.
        chain: Vec<TaskKey>,
    },
}
