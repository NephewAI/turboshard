//! The log line for members that run their own commands instead of a batch.

use std::collections::BTreeMap;
use std::fmt::Display;

use turboshard_plan::{TaskKey, TaskName};

use super::BATCH_LOG_TARGET;

/// The members that run alone, counted by their task name.
#[derive(Debug, Default)]
pub(crate) struct AloneTally<'a>(BTreeMap<&'a TaskName, usize>);

impl<'a> FromIterator<&'a TaskKey> for AloneTally<'a> {
    fn from_iter<I: IntoIterator<Item = &'a TaskKey>>(tasks: I) -> Self {
        Self(tasks.into_iter().fold(BTreeMap::new(), |mut tally, key| {
            let count = tally.entry(&key.task).or_default();
            *count = count.saturating_add(1);
            tally
        }))
    }
}

impl AloneTally<'_> {
    /// Logs one line per task name saying how many of its members run alone,
    /// and why.
    pub(crate) fn log_reason(&self, reason: &impl Display) {
        self.0.iter().for_each(|(name, count)| {
            tracing::info!(
                target: BATCH_LOG_TARGET,
                "batch `{name}`: {count} members run alone: {reason}",
            );
        });
    }
}
