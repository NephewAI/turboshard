//! The text each miss kind prints as in the plan's log.

use rstest::rstest;

use super::*;

#[rstest]
#[case(MissKind::NoCandidate, "no candidate")]
#[case(MissKind::Undecodable, "undecodable trace")]
#[case(MissKind::FileChanged, "file changed")]
#[case(MissKind::ListingChanged, "listing changed")]
#[case(MissKind::PathAppeared, "path appeared")]
#[case(MissKind::Lockfile, "lockfile")]
#[case(MissKind::UntrackedRead, "untracked read")]
fn each_miss_kind_prints_as_its_log_text(
    #[case] kind: MissKind,
    #[case] text: &str,
) {
    assert_eq!(kind.to_string(), text);
}
