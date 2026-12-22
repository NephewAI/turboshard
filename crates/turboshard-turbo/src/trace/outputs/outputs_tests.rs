//! Which paths a declared output may cover.

use rstest::rstest;

use super::*;

#[rstest]
#[case::matched("dist/**", "p/dist/a.js", true)]
#[case::the_way_there("dist/**", "p", true)]
#[case::the_whole_package("**", "p/src/a.js", true)]
#[case::a_name_that_goes_on("dist/**", "p/distant/a.js", false)]
#[case::an_escaped_name("a\\<b/*.ts", "p/a<b/c.ts", true)]
#[case::elsewhere("dist/**", "p/src/a.js", false)]
#[case::below_a_glob_that_does_not_parse("dist/[", "p/dist/a.js", true)]
#[case::from_the_root("$TURBO_ROOT$/gen/*.ts", "gen/a.ts", true)]
fn an_output_covers_its_matches_and_the_way_to_them(
    #[case] glob: &str,
    #[case] path: &str,
    #[case] covered: bool,
) {
    let build = "a#build".parse().unwrap();
    let beside = ["a", "p-q", "p/disk", "p/dist.old", "z"];
    let outputs: DeclaredOutputs = std::iter::once(("p", glob))
        .chain(beside.map(|directory| (directory, "none/x")))
        .map(|(at, glob)| DeclaredOutput::read_glob(&build, at, glob))
        .collect();
    let other = "a#test".parse().unwrap();
    assert_eq!(outputs.has_other_output(&other, path), covered);
}

#[test]
fn a_miss_on_an_output_says_whose_it_is() {
    let kind = MissKind::UncheckedOutput;
    assert_eq!(kind.to_string(), "another task's output");
}
