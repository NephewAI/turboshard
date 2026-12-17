//! The JSON text a trace is stored as.

use super::format::Trace;

/// # Trace JSON
///
/// The compact JSON text of a trace, as it is stored in a cache.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TraceJson(String);

impl From<String> for TraceJson {
    fn from(text: String) -> Self {
        Self(text)
    }
}

impl TraceJson {
    /// # Encode Trace
    ///
    /// Writes `trace` as compact JSON.
    pub fn encode_trace(trace: &Trace) -> Result<Self, serde_json::Error> {
        serde_json::to_string(trace).map(Self)
    }

    /// # Decode Trace
    ///
    /// Reads the trace back from the JSON text, and fails on text that is not
    /// a trace of a format this version knows.
    pub fn decode_trace(&self) -> Result<Trace, serde_json::Error> {
        serde_json::from_str(&self.0)
    }

    /// # Trace JSON Text
    ///
    /// Gives the JSON text.
    #[must_use]
    pub fn as_text(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod codec_tests;
