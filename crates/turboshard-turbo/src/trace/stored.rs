//! Traces and bundles as stored, with each trace's body left undecoded.

use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::value::RawValue;

use super::format::{Trace, TraceIdentity};

/// The one field of a stored trace that a reader looks at before it decodes
/// the rest.
#[derive(Deserialize)]
struct IdentityOnly {
    /// Which task run the trace records.
    identity: TraceIdentity,
}

/// # Stored Trace
///
/// A trace as stored: its identity decoded and the rest of its JSON text kept
/// as it was read, so that a trace nobody needs costs its text and no decoded
/// paths. It decodes into a [`Trace`] when a task needs it.
#[derive(Debug, Clone)]
pub struct StoredTrace {
    /// Which task run the trace records.
    identity: TraceIdentity,
    /// The JSON text of the whole trace.
    pub(super) text: Box<RawValue>,
}

impl StoredTrace {
    /// # Store Trace
    ///
    /// Keeps `trace` as its JSON text.
    pub fn store_trace(trace: &Trace) -> Result<Self, serde_json::Error> {
        Ok(Self {
            identity: trace.identity.clone(),
            text: serde_json::value::to_raw_value(trace)?,
        })
    }

    /// # Trace Identity
    ///
    /// Gives which task run the trace records.
    #[must_use]
    pub const fn identity(&self) -> &TraceIdentity {
        &self.identity
    }

    /// # Decode Stored Trace
    ///
    /// Decodes the whole trace, and fails on text that is not a trace of a
    /// format this version knows.
    pub fn decode_stored(&self) -> Result<Trace, serde_json::Error> {
        serde_json::from_str(self.text.get())
    }
}

impl PartialEq for StoredTrace {
    fn eq(&self, other: &Self) -> bool {
        self.identity == other.identity && self.text.get() == other.text.get()
    }
}

impl Eq for StoredTrace {}

impl<'de> Deserialize<'de> for StoredTrace {
    fn deserialize<D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Self, D::Error> {
        let text = Box::<RawValue>::deserialize(deserializer)?;
        let head: IdentityOnly =
            serde_json::from_str(text.get()).map_err(D::Error::custom)?;
        Ok(Self {
            identity: head.identity,
            text,
        })
    }
}

impl Serialize for StoredTrace {
    fn serialize<S: Serializer>(
        &self,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        self.text.serialize(serializer)
    }
}

/// # Stored Bundle
///
/// Traces that one shard of one run attempt recorded and found fit to upload,
/// or the traces the plan carried forward into the run, stored as one JSON
/// entry under a bundle key. Each trace is left undecoded.
///
/// # Examples
///
/// ```
/// use turboshard_turbo::StoredBundle;
///
/// let text = r#"{"traces":[]}"#;
/// let bundle = StoredBundle::decode_stored_bundle(text).unwrap();
/// assert!(bundle.traces.is_empty());
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoredBundle {
    /// The traces, in the order they were stored.
    pub traces: Vec<StoredTrace>,
}

impl StoredBundle {
    /// # Decode Stored Bundle
    ///
    /// Reads a bundle from JSON text, decoding only each trace's identity.
    pub fn decode_stored_bundle(text: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(text)
    }
}

#[cfg(test)]
mod stored_tests;
