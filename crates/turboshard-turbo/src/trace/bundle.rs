//! The traces of one shard, stored as a single entry so that a plan reads a
//! run's traces with one request per shard.

use bolero_generator::{TypeGenerator, produce};
use serde::{Deserialize, Serialize};

use super::format::Trace;
use super::hazard::RecordedTrace;
use super::key::WeakKey;

/// # Trace Bundle
///
/// Every trace that one shard of one run attempt recorded and found fit to
/// upload, plus the traces the plan carried forward into the run. It is stored
/// as one JSON entry under a bundle key.
///
/// # Examples
///
/// ```
/// use turboshard_turbo::TraceBundle;
///
/// let bundle = TraceBundle::default();
/// let text = bundle.encode_bundle().unwrap();
/// assert_eq!(TraceBundle::decode_bundle(&text).unwrap(), bundle);
/// ```
#[derive(
    Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TypeGenerator,
)]
pub struct TraceBundle {
    /// The traces, none of which has a hazard.
    #[generator(produce::<Vec<_>>().with().len(0usize..=2))]
    pub traces: Vec<Trace>,
}

impl TraceBundle {
    /// # Bundle Uploadable Traces
    ///
    /// Bundles the traces of `recorded` that have no hazard and a weak key.
    #[must_use]
    pub fn bundle_uploadable(recorded: &[RecordedTrace]) -> Self {
        Self {
            traces: recorded
                .iter()
                .filter(|found| found.is_uploadable())
                .filter(|found| found.trace.identity.weak_key.is_some())
                .map(|found| found.trace.clone())
                .collect(),
        }
    }

    /// # Encode Bundle
    ///
    /// Writes the bundle as compact JSON.
    pub fn encode_bundle(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string(self)
    }

    /// # Decode Bundle
    ///
    /// Reads a bundle back from JSON text.
    pub fn decode_bundle(text: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(text)
    }

    /// # Find Candidate Traces
    ///
    /// Lists the traces of the task whose weak key is `weak`.
    pub fn find_candidates<'a>(
        &'a self,
        task: &'a turboshard_plan::TaskKey,
        weak: &'a WeakKey,
    ) -> impl Iterator<Item = &'a Trace> {
        self.traces.iter().filter(move |trace| {
            trace.identity.task == *task
                && trace.identity.weak_key.as_ref() == Some(weak)
        })
    }
}

#[cfg(test)]
mod bundle_tests;
