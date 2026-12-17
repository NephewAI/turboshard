//! The task traces stored as entries of the GitHub Actions cache.

use eyre::WrapErr as _;
use turboshard_turbo::{Trace, TraceJson, TraceKey};

use super::ActionsPlanCache;

impl ActionsPlanCache {
    /// Names the cache entry of a task's trace.
    fn name_trace_entry(key: &TraceKey) -> String {
        format!("turboshard-trace-{}", key.derive_trace_hash())
    }

    /// Stores a task's trace under its key's entry.
    pub(crate) async fn put_trace(
        &self,
        key: &TraceKey,
        trace: &Trace,
    ) -> eyre::Result<()> {
        let text = TraceJson::encode_trace(trace)?;
        self.write_entry(
            &Self::name_trace_entry(key),
            text.as_text().as_bytes().to_vec(),
        )
        .await
        .wrap_err("the cache service refused the trace")
    }

    /// Reads the trace stored under a key; `None` means the cache holds none.
    pub(crate) async fn read_trace(
        &self,
        key: &TraceKey,
    ) -> eyre::Result<Option<Trace>> {
        let read = self.read_entry(&Self::name_trace_entry(key)).await?;
        let text = read.map(String::from_utf8).transpose()?;
        Ok(text
            .map(|text| TraceJson::from(text).decode_trace())
            .transpose()?)
    }
}
