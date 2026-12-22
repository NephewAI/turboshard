//! Store directory names as pnpm 12 writes them.

use rstest::rstest;

use super::*;

#[rstest]
#[case::plain("a@1.0.0", "a@1.0.0")]
#[case::scoped("@s/a@1.0.0", "@s+a@1.0.0")]
#[case::with_peers(
    "a@1.0.0(b@2.0.0)(@s/c@3.0.0)",
    "a@1.0.0_b@2.0.0_@s+c@3.0.0"
)]
fn a_short_name_is_written_flat(#[case] key: &str, #[case] wanted: &str) {
    assert_eq!(DependencyPath(key).name_directory(120), wanted);
}

#[rstest]
#[case::long(&"a".repeat(130))]
#[case::with_capitals("JSONStream@1.3.5")]
fn a_long_or_capital_name_is_cut_and_hashed(#[case] key: &str) {
    let named = DependencyPath(key).name_directory(120);
    let (start, hash) = named.rsplit_once('_').unwrap();
    assert!(key.starts_with(start) && named.len() <= 120, "{named}");
    assert_eq!(hash.len(), 32);
}
