//! Property tests for the upload tally.

use bolero::check;

use super::*;

#[test]
fn a_tally_prints_its_three_counts() {
    check!()
        .with_type::<(u8, u8, u8)>()
        .for_each(|(stored, held, failed)| {
            let tally = UploadTally {
                stored: usize::from(*stored),
                held_back: usize::from(*held),
                failed: usize::from(*failed),
            };
            let text = format!(
                "traces: {stored} stored, {held} held back, {failed} failed"
            );
            assert_eq!(tally.to_string(), text);
        });
}

#[test]
fn counting_outcomes_counts_each_kind_once_per_outcome() {
    check!()
        .with_type::<Vec<UploadOutcome>>()
        .for_each(|outcomes| {
            let tally = outcomes
                .iter()
                .fold(UploadTally::default(), |tally, outcome| {
                    tally.count(*outcome)
                });
            let of = |kind: UploadOutcome| {
                outcomes.iter().filter(|outcome| **outcome == kind).count()
            };
            assert_eq!(tally.stored, of(UploadOutcome::Stored));
            assert_eq!(tally.held_back, of(UploadOutcome::HeldBack));
            assert_eq!(tally.failed, of(UploadOutcome::Failed));
        });
}

#[test]
fn failing_the_stored_traces_moves_them_to_failed_and_keeps_the_rest() {
    check!()
        .with_type::<(u8, u8, u8)>()
        .for_each(|(stored, held, failed)| {
            let tally = UploadTally {
                stored: usize::from(*stored),
                held_back: usize::from(*held),
                failed: usize::from(*failed),
            };
            let moved = tally.fail_stored();
            assert_eq!(moved.stored, 0);
            assert_eq!(moved.held_back, tally.held_back);
            let failures = tally.stored.saturating_add(tally.failed);
            assert_eq!(moved.failed, failures);
        });
}
