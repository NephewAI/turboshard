//! The tasks that a held-back hook says the changes cannot affect.

use std::collections::BTreeSet;

use turboshard_plan::TaskKey;
use turboshard_setups::FailedSetupError;
use turboshard_setups::protocol::EntryName;

use super::offered_tasks::OfferedTask;

/// The output in which a hook lists the tasks that the changes cannot affect.
const ANSWER: &str = "unaffected";

/// Why the answer of a held-back hook counts for nothing.
#[derive(Debug, thiserror::Error)]
pub(super) enum TraceHookError {
    /// A step of the hook failed.
    #[error("{}", .0.reason)]
    Step(FailedSetupError),
    /// The answer is no JSON list of task ids.
    #[error("its output `{ANSWER}` is no JSON list of task ids")]
    Unreadable(#[from] serde_json::Error),
    /// The answer names a task that the hook was not asked about.
    #[error("its output `{ANSWER}` names `{0}`, which it was not asked about")]
    NotOffered(TaskKey),
}

/// The tasks a hook named, each of which it was asked about.
pub(super) struct UnaffectedTasks(pub(super) BTreeSet<TaskKey>);

impl UnaffectedTasks {
    /// Names the output that holds the answer.
    pub(super) fn name_output() -> EntryName {
        EntryName::from(ANSWER)
    }

    /// Reads the JSON list `text`, where empty text names no task, and fails
    /// when it names a task that is not among `offered`.
    pub(super) fn parse_answer(
        text: &str,
        offered: &[OfferedTask],
    ) -> Result<Self, TraceHookError> {
        let named = Some(text)
            .filter(|text| !text.is_empty())
            .map(serde_json::from_str::<BTreeSet<TaskKey>>)
            .transpose()?
            .unwrap_or_default();
        let known: BTreeSet<&TaskKey> =
            offered.iter().map(|offer| &offer.task).collect();
        match named.iter().find(|task| !known.contains(task)) {
            Some(other) => Err(TraceHookError::NotOffered(other.clone())),
            None => Ok(Self(named)),
        }
    }
}
