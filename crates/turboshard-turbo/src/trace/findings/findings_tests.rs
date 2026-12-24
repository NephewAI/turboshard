//! The paths that block skips, counted and cut.

use rstest::rstest;
use turboshard_plan::ReportCount;

use super::*;

/// Findings where task `t<n>` missed with each of `misses`.
fn miss_all(misses: &[(MissKind, &str)]) -> TraceFindings {
    misses.iter().enumerate().fold(
        TraceFindings::default(),
        |found, (at, (kind, detail))| {
            found.with_verdict(
                &format!("p{at}#test").parse().unwrap(),
                Err(FailedVerdict {
                    miss: TraceMiss::about(*kind, detail),
                    closest: None,
                }),
            )
        },
    )
}

#[rstest]
#[case::a_deep_path_is_cut_to_four_components(
    "/home/runner/actions-runner/_work/_tool/node",
    "/home/runner/actions-runner/_work"
)]
#[case::a_short_path_stays("/home/runner", "/home/runner")]
#[case::a_repository_path_stays_relative(
    "packages/app/src/deep/a.ts",
    "packages/app/src/deep"
)]
#[case::a_package_stays("left-pad@1.3.0", "left-pad@1.3.0")]
fn a_miss_path_is_cut_to_its_first_four_components(
    #[case] detail: &str,
    #[case] wanted: &str,
) {
    let found = miss_all(&[(MissKind::UntrackedRead, detail)]);
    let paths = found.count_miss_paths();
    assert_eq!(
        paths.get(&MissKind::UntrackedRead),
        Some(&vec![MissPath {
            path: wanted.to_owned(),
            count: ReportCount(1)
        }])
    );
}

#[test]
fn the_most_common_paths_come_first_and_at_most_five_are_kept() {
    let mut misses = vec![(MissKind::UntrackedRead, "/a/1"); 1];
    misses.extend(vec![(MissKind::UntrackedRead, "/b/1"); 3]);
    misses.extend(vec![(MissKind::UntrackedRead, "/c/1"); 2]);
    misses.extend(
        ["/d/1", "/e/1", "/f/1", "/g/1"]
            .map(|path| (MissKind::UntrackedRead, path)),
    );
    misses.push((MissKind::FileChanged, "src/a.ts"));
    misses.push((MissKind::NoCandidate, ""));
    let paths = miss_all(&misses).count_miss_paths();
    let untracked: Vec<(&str, u32)> = paths[&MissKind::UntrackedRead]
        .iter()
        .map(|found| (found.path.as_str(), found.count.0))
        .collect();
    assert_eq!(
        untracked,
        [
            ("/b/1", 3),
            ("/c/1", 2),
            ("/a/1", 1),
            ("/d/1", 1),
            ("/e/1", 1)
        ]
    );
    assert_eq!(paths[&MissKind::FileChanged].len(), 1);
    assert!(!paths.contains_key(&MissKind::NoCandidate));
}

#[test]
fn the_misses_are_worded_as_counts_then_the_paths_of_each_kind() {
    let found = miss_all(&[
        (MissKind::UntrackedRead, "/home/runner/.cache/pnpm/store/v3"),
        (MissKind::UntrackedRead, "/home/runner/.cache/pnpm/store/v4"),
        (MissKind::FileChanged, "src/a.ts"),
        (MissKind::NoCandidate, ""),
    ]);
    assert_eq!(
        found.describe_misses(),
        [
            "traces: misses: no candidate 1, file changed 1, untracked read 2",
            "traces: file changed: src/a.ts 1",
            "traces: untracked read: /home/runner/.cache/pnpm 2",
        ]
    );
    assert!(TraceFindings::default().describe_misses().is_empty());
}
