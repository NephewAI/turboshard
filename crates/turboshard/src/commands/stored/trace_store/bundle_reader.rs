//! Reads trace bundles from the plan cache, a few at a time.

use futures::StreamExt as _;
use tokio::sync::mpsc;
use turboshard_turbo::{BundleKey, StoredBundle};

use crate::commands::stored::PlanCache;

/// How many bundle reads run at once. A bundle can hold a hundred traces of
/// several megabytes, so a few fill the memory of a small runner.
const READ_CONCURRENCY: usize = 4;

/// # Bundle Reader
///
/// Reads bundles from the plan cache, and hands each to a bounded queue, so
/// that a slow consumer holds the reads back.
pub(super) struct BundleReader<'a>(pub(super) &'a PlanCache);

impl BundleReader<'_> {
    /// Reads the bundles of `keys` in order, and sends each, or `None` for one
    /// the cache does not hold, until the receiver is gone. A bundle the cache
    /// cannot give is logged and sent as `None`.
    pub(super) async fn send_bundles(
        &self,
        keys: Vec<BundleKey>,
        sender: mpsc::Sender<Option<StoredBundle>>,
    ) {
        futures::stream::iter(keys)
            .map(|key| async move {
                self.0.read_bundle(&key).await.unwrap_or_else(|error| {
                    tracing::warn!("couldn't read a trace bundle: {error:#}");
                    None
                })
            })
            .buffered(READ_CONCURRENCY)
            .for_each(|bundle| {
                let sender = &sender;
                async move {
                    sender.send(bundle).await.ok();
                }
            })
            .await;
    }
}
