//! A shard's failed tasks.

use std::str::FromStr;

use bolero_generator::{TypeGenerator, produce};

use super::{CacheError, FailedRecord};

/// A shard's failed tasks, stored as `failed.ndjson`.
#[derive(Debug, Clone, Default, PartialEq, Eq, TypeGenerator)]
pub struct FailedList(
    #[generator(produce::<Vec<_>>().with().len(0usize..=3))]
    pub  Vec<FailedRecord>,
);

impl FailedList {
    /// One JSON object per line.
    pub(super) fn encode_ndjson(&self) -> Result<String, CacheError> {
        let lines = self.0.iter().map(serde_json::to_string);
        let lines: Result<Vec<_>, _> = lines.collect();
        let lines = lines.map_err(|error| CacheError::from_value(&error))?;
        Ok(lines.join("\n"))
    }
}

impl FromStr for FailedList {
    type Err = CacheError;

    /// Reads one JSON object per line, skipping blank lines.
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let lines = text.lines().filter(|line| !line.trim().is_empty());
        let records: Result<Vec<FailedRecord>, _> =
            lines.map(serde_json::from_str).collect();
        let records =
            records.map_err(|error| CacheError::from_value(&error))?;
        Ok(Self(records))
    }
}
