//! Reads trace bundles from the plan cache, a few at a time.

use futures::StreamExt as _;
use tokio::sync::mpsc;
use turboshard_turbo::{BundleKey, StoredBundle};

use crate::commands::stored::PlanCache;

/// How many bundle reads run at once.
const READ_CONCURRENCY: usize = 16;

/// # Bundle Reader
///
/// Reads bundles from the plan cache, and hands each to a bounded queue, so
/// that a slow consumer holds the reads back.
pub(super) struct BundleReader<'a>(pub(super) &'a PlanCache);

impl BundleReader<'_> {
    /// Reads the bundles of `keys` in order, and sends each that the cache
    /// holds, until the receiver is gone. A bundle the cache cannot give is
    /// logged and skipped.
    pub(super) async fn send_bundles(
        &self,
        keys: Vec<BundleKey>,
        sender: mpsc::Sender<StoredBundle>,
    ) {
        futures::stream::iter(keys)
            .map(|key| async move {
                self.0.read_bundle(&key).await.unwrap_or_else(|error| {
                    tracing::warn!("couldn't read a trace bundle: {error:#}");
                    None
                })
            })
            .buffered(READ_CONCURRENCY)
            .filter_map(futures::future::ready)
            .for_each(|bundle| {
                let sender = &sender;
                async move {
                    sender.send(bundle).await.ok();
                }
            })
            .await;
    }
}
