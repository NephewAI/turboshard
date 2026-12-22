//! Judges the bundles of recent runs as they arrive, and logs how far it got.

use std::future::Future;

use futures::StreamExt as _;
use tokio::sync::mpsc;
use turboshard_turbo::{
    HeadView, StoredBundle, TraceFinder, TraceFindings, TraceJudging,
};

use crate::logging::PHASE_TARGET;

/// How many parts the reading is divided into for progress lines.
const PROGRESS_PARTS: usize = 10;

/// # Bundle Progress
///
/// How many of the shards' bundles the reading is to settle have been dealt
/// with to their last part, and when that crosses a tenth of them.
#[derive(Debug, Clone, Copy)]
struct BundleProgress {
    /// The bundles dealt with, found or not.
    dealt: usize,
    /// The bundles to deal with.
    total: usize,
}

impl BundleProgress {
    /// Counts one more bundle dealt with.
    const fn with_one_more(self) -> Self {
        Self {
            dealt: self.dealt.saturating_add(1),
            ..self
        }
    }

    /// Which tenth the bundles dealt with have reached.
    fn to_tenth(self) -> usize {
        self.dealt
            .saturating_mul(PROGRESS_PARTS)
            .checked_div(self.total)
            .unwrap_or(0)
    }

    /// Whether the last bundle dealt with reached a tenth that the one before
    /// it had not.
    fn has_reached_tenth(self) -> bool {
        let before = Self {
            dealt: self.dealt.saturating_sub(1),
            ..self
        };
        self.to_tenth() > before.to_tenth()
    }

    /// Logs how far `finder` got, when the last bundle reached a tenth.
    fn log_reached_tenth<Head: HeadView>(self, finder: &TraceFinder<'_, Head>) {
        if self.has_reached_tenth() {
            let bytes = finder.count_read_bytes().0;
            let megabytes = bytes.checked_div(1_000_000).unwrap_or(0);
            let settled = finder.count_settled();
            tracing::info!(
                target: PHASE_TARGET,
                "read and matched {} of {} trace bundles ({megabytes} MB of \
                 traces), {settled} tasks settled",
                self.dealt,
                self.total,
            );
        }
    }
}

/// # Judge Arriving Bundles
///
/// Takes the parts from `receiver`, in the order they were sent, and judges
/// each as `judging` resolves; `None` ends a shard's bundle. Each part is
/// dropped once judged, so only the parts in flight are in memory. About every
/// tenth of the `total` bundles it logs how much trace text it has read and how
/// many tasks are settled.
pub(super) async fn judge_arriving<Head: HeadView>(
    receiver: mpsc::Receiver<Option<StoredBundle>>,
    total: usize,
    judging: impl Future<Output = TraceJudging<Head>>,
) -> TraceFindings {
    let judging = judging.await;
    let progress = BundleProgress { dealt: 0, total };
    let (finder, _) =
        futures::stream::unfold(receiver, |mut receiver| async move {
            receiver.recv().await.map(|bundle| (bundle, receiver))
        })
        .fold(
            (TraceFinder::open_finder(&judging), progress),
            |(finder, progress), part| {
                let next = if let Some(part) = part {
                    (finder.find_in_bundle(part), progress)
                } else {
                    let progress = progress.with_one_more();
                    progress.log_reached_tenth(&finder);
                    (finder, progress)
                };
                futures::future::ready(next)
            },
        )
        .await;
    finder.finish_findings()
}

#[cfg(test)]
mod bundle_judge_tests;
