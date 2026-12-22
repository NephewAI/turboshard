//! Reads trace bundles from the plan cache, a few at a time.

use futures::{Stream, StreamExt as _, stream};
use tokio::sync::mpsc;
use turboshard_turbo::{BundleKey, BundlePart, StoredBundle};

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
    /// Reads the parts of each of `keys` in order, and sends each, then `None`
    /// for the first one the cache does not hold, until the receiver is gone.
    /// A part the cache cannot give is logged and counts as missing.
    pub(super) async fn send_bundles(
        &self,
        keys: Vec<BundleKey>,
        sender: mpsc::Sender<Option<StoredBundle>>,
    ) {
        stream::iter(keys)
            .map(|key| async move {
                let first = self.read_part(&key, BundlePart::default()).await;
                (key, first)
            })
            .buffered(READ_CONCURRENCY)
            .flat_map(|(key, first)| self.stream_parts(key, first))
            .for_each(|bundle| {
                let sender = &sender;
                async move {
                    sender.send(bundle).await.ok();
                }
            })
            .await;
    }

    /// Gives `first` and the parts of `key` after it, up to and with the first
    /// missing one.
    fn stream_parts(
        &self,
        key: BundleKey,
        first: Option<StoredBundle>,
    ) -> impl Stream<Item = Option<StoredBundle>> {
        let later = stream::iter(std::iter::successors(
            Some(BundlePart::default().next_part()),
            |part| Some(part.next_part()),
        ))
        .map(move |part| {
            let key = key.clone();
            async move { self.read_part(&key, part).await }
        })
        .buffered(READ_CONCURRENCY);
        let parts = stream::once(std::future::ready(first)).chain(later);
        stream::unfold(Some(Box::pin(parts)), |parts| async {
            let mut parts = parts?;
            let bundle = parts.next().await?;
            let rest = bundle.is_some().then_some(parts);
            Some((bundle, rest))
        })
    }

    /// Reads one part of `key`; `None` when the cache does not hold it or
    /// cannot give it.
    async fn read_part(
        &self,
        key: &BundleKey,
        part: BundlePart,
    ) -> Option<StoredBundle> {
        let key = BundleKey {
            part,
            ..key.clone()
        };
        self.0.read_bundle(&key).await.unwrap_or_else(|error| {
            tracing::warn!("couldn't read a trace bundle: {error:#}");
            None
        })
    }
}
