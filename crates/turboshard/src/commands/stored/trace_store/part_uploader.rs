//! Gathers the traces of a shard into parts and stores each part as soon as it
//! is full.

use futures::StreamExt as _;
use futures::stream;
use tokio::sync::mpsc::UnboundedReceiver;
use turboshard_plan::{RunAttempt, RunId, ShardName, TaskKey};
use turboshard_turbo::{
    BundleKey, RecordedTrace, StoredBundle, StoredTrace, TraceBytes,
};

use super::TraceStore;
use super::part_limits::PartLimits;
use super::tally::{UploadOutcome, UploadTally};
use crate::logging::PHASE_TARGET;

/// The traces gathered so far and what became of the earlier ones.
struct PartUploader<'a> {
    /// Where the parts go.
    store: &'a TraceStore,
    /// The key of the part being gathered.
    key: BundleKey,
    /// What fills a part.
    limits: PartLimits,
    /// The traces of the part being gathered.
    gathered: Vec<StoredTrace>,
    /// The size of their text.
    bytes: TraceBytes,
    /// What became of the traces that left the part.
    tally: UploadTally,
    /// The traces that stay out, each with why.
    held_back: Vec<(TaskKey, String)>,
}

impl PartUploader<'_> {
    /// Adds a trace to the part, or holds it back, and stores the part once it
    /// is full.
    async fn take_trace(mut self, recorded: RecordedTrace) -> Self {
        let stored = Some(&recorded)
            .filter(|found| found.is_uploadable())
            .filter(|found| found.trace.identity.weak_key.is_some())
            .and_then(|found| StoredTrace::store_trace(&found.trace).ok());
        let Some(stored) = stored else {
            self.tally = self.tally.count(UploadOutcome::HeldBack);
            let hazards = recorded.describe_hazards();
            self.held_back.push((recorded.trace.identity.task, hazards));
            return self;
        };
        self.bytes = self.bytes.add_trace(&stored);
        self.gathered.push(stored);
        let full = self.gathered.len() >= self.limits.traces
            || self.bytes.0 >= self.limits.bytes.0;
        if full { self.store_part().await } else { self }
    }

    /// Stores the gathered traces as one part. A part the cache refuses is
    /// logged and counted, and its number goes to the next part, so that it
    /// leaves no gap. The turbo cache uploads in the background and reports no
    /// failure here.
    async fn store_part(mut self) -> Self {
        let bundle = StoredBundle {
            traces: std::mem::take(&mut self.gathered),
        };
        self.bytes = TraceBytes::default();
        if bundle.traces.is_empty() {
            return self;
        }
        let stored = self.store.cache.put_bundle(&self.key, &bundle).await;
        let outcome = match stored {
            Ok(()) => {
                self.key.part = self.key.part.next_part();
                UploadOutcome::Stored
            }
            Err(error) => {
                tracing::warn!("couldn't store the traces: {error:#}");
                UploadOutcome::Failed
            }
        };
        self.tally = bundle
            .traces
            .iter()
            .fold(self.tally, |tally, _| tally.count(outcome));
        self
    }

    /// Stores the last part, waits until the cache holds every part, and logs
    /// the traces that stayed out.
    async fn finish_upload(self) -> UploadTally {
        let done = self.store_part().await;
        done.held_back.iter().for_each(|(task, hazards)| {
            tracing::info!(
                target: PHASE_TARGET,
                "trace of {task} held back: {hazards}",
            );
        });
        if done.tally.stored == 0 {
            return done.tally;
        }
        match done.store.cache.finish_uploads().await {
            Ok(()) => done.tally,
            Err(error) => {
                tracing::warn!("couldn't store the traces: {error:#}");
                done.tally.fail_stored()
            }
        }
    }
}

impl TraceStore {
    /// Stores the traces of `arriving` that have no hazard as the parts of
    /// `shard`'s bundle, each as soon as `limits` are reached and the rest once
    /// the sender is gone, then waits until the cache holds them all, and
    /// logs what became of them.
    pub(crate) async fn upload_arriving(
        &self,
        at: (RunId, RunAttempt),
        shard: &ShardName,
        limits: PartLimits,
        arriving: UnboundedReceiver<RecordedTrace>,
    ) -> UploadTally {
        let uploader = PartUploader {
            store: self,
            key: self.build_bundle_key(at.0, at.1, shard.clone()),
            limits,
            gathered: Vec::new(),
            bytes: TraceBytes::default(),
            tally: UploadTally::default(),
            held_back: Vec::new(),
        };
        stream::unfold(arriving, |mut arriving| async move {
            arriving.recv().await.map(|recorded| (recorded, arriving))
        })
        .fold(uploader, PartUploader::take_trace)
        .await
        .finish_upload()
        .await
        .log_counts()
    }
}
