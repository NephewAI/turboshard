//! Which listings of a bundler only look up names.

use rstest::rstest;

use super::*;

/// Tells how the log line `listing` touched its path in a repository with an
/// install and three directories, where `$` stands for the root, `others` are
/// the log's other lines, and `start` tells the time once all of that is there.
fn tell_access(
    listing: &str,
    others: &str,
    start: fn() -> SystemTime,
) -> Option<AccessKind> {
    let dir = tempfile::tempdir().unwrap();
    let store = dir.path().join("node_modules/.pnpm");
    for made in ["src/a", "src/b", "flat"] {
        std::fs::create_dir_all(dir.path().join(made)).unwrap();
    }
    std::fs::create_dir_all(store.join("a@1/node_modules/a")).unwrap();
    std::fs::create_dir_all(store.join("node_modules/@s")).unwrap();
    let link = store.join("node_modules/@s/a");
    std::os::unix::fs::symlink(store.join("a@1/node_modules/a"), link).unwrap();
    std::fs::write(store.join("lock.yaml"), "").unwrap();
    let root = dir.path().to_string_lossy();
    let read_line = |line: &str| line.replace('$', &root).parse().unwrap();
    BundlerListings {
        classifier: &PathClassifier::new(&root),
        lines: &others.lines().map(read_line).collect(),
        started: start(),
    }
    .find_access(&read_line(listing))
}

#[rstest]
#[case::with_a_directory_passed("$/src", "b $/src/a", true)]
#[case::with_every_directory_entered("$/src", "b $/src/a\nb $/src/b", false)]
#[case::with_a_directory_that_another_program_listed(
    "$/src",
    "b $/src/a\nd $/src/b",
    true
)]
#[case::without_directories("$/flat", "", false)]
#[case::of_the_store(
    "$/node_modules/.pnpm",
    "b $/node_modules/.pnpm/a@1",
    true
)]
#[case::of_the_store_and_all_in_it(
    "$/node_modules/.pnpm",
    "b $/node_modules/.pnpm/a@1\nb $/node_modules/.pnpm/node_modules",
    false
)]
#[case::of_hoisted_links("$/node_modules/.pnpm/node_modules", "", true)]
#[case::of_links_alone("$/node_modules/.pnpm/node_modules/@s", "", true)]
fn a_bundlers_listing_is_a_lookup(
    #[case] path: &str,
    #[case] others: &str,
    #[case] is_lookup: bool,
) {
    let access = tell_access(&format!("b {path}"), others, SystemTime::now);
    assert_eq!(access == Some(AccessKind::LookUp), is_lookup);
    let by_another = tell_access(&format!("d {path}"), others, SystemTime::now);
    assert_eq!(by_another, Some(AccessKind::List));
}

#[test]
fn a_directory_younger_than_the_task_shows_nothing() {
    let access = tell_access("b $/src", "b $/src/a", || SystemTime::UNIX_EPOCH);
    assert_eq!(access, Some(AccessKind::List));
}
