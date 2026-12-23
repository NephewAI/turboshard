//! Which manifests have the same programs.

use rstest::rstest;

use super::*;

/// A manifest with one program.
const MAKER: &str = r#"{"version":"1.0.0","bin":{"make":"make.mjs"}}"#;

#[rstest]
#[case::with_another_version(
    r#"{"version":"2.0.0","bin":{"make":"make.mjs"}}"#,
    true
)]
#[case::with_another_file(r#"{"bin":{"make":"other.mjs"}}"#, false)]
#[case::with_a_directory_of_programs(
    r#"{"bin":{"make":"make.mjs"},"directories":{"bin":"bin"}}"#,
    false
)]
#[case::without_programs(r#"{"version":"1.0.0"}"#, false)]
#[case::that_does_not_parse("{", false)]
fn a_manifest_has_the_programs_it_names(
    #[case] text: &str,
    #[case] is_same: bool,
) {
    let before = DeclaredPrograms::hash_programs(MAKER);
    assert!(before.is_some());
    assert_eq!(DeclaredPrograms::hash_programs(text) == before, is_same);
}
