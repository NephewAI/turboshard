//! The progress lines of judging bundles as they arrive.

use rstest::rstest;
use tracing::instrument::WithSubscriber as _;
use tracing_subscriber::filter::LevelFilter;
use turboshard_turbo::{MemoryHead, StoredBundle, TraceJudging};

use super::*;
use crate::lib_tests::helpers::CaptureBuffer;
use crate::logging::LoggingSetup;

/// Judges `total` bundles, the first `found` of which the cache held, and
/// gives the log lines written.
async fn log_progress(total: usize, found: usize) -> Vec<String> {
    let (sender, receiver) = mpsc::channel(total.saturating_mul(2).max(1));
    (0..total).for_each(|at| {
        if at < found {
            sender.try_send(Some(StoredBundle::default())).unwrap();
        }
        sender.try_send(None).unwrap();
    });
    drop(sender);
    let seen = CaptureBuffer::default();
    let logging = LoggingSetup::with_level(LevelFilter::WARN);
    let findings = judge_arriving(receiver, total, async {
        TraceJudging::<MemoryHead>::default()
    })
    .with_subscriber(logging.build_subscriber(seen.clone()))
    .await;
    assert!(findings.matched.is_empty());
    seen.written_text().lines().map(str::to_owned).collect()
}

#[rstest]
#[case::no_bundles_log_nothing(0, 0, &[])]
#[case::a_few_bundles_log_each(3, 2, &[1, 2, 3])]
#[case::many_bundles_log_each_tenth(
    20,
    20,
    &[2, 4, 6, 8, 10, 12, 14, 16, 18, 20]
)]
#[tokio::test(flavor = "multi_thread")]
async fn progress_is_logged_about_every_tenth_of_the_bundles(
    #[case] total: usize,
    #[case] found: usize,
    #[case] reached: &[usize],
) {
    let lines = log_progress(total, found).await;
    assert_eq!(lines.len(), reached.len());
    for (line, at) in lines.iter().zip(reached) {
        let wanted = format!(
            "read and matched {at} of {total} trace bundles (0 MB of traces), \
             0 tasks settled"
        );
        assert!(line.ends_with(&wanted), "{line}");
    }
}
