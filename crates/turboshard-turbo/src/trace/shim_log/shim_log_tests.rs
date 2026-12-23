//! Property tests for the shim's log lines.

use bolero::check;
use rstest::rstest;

use super::*;

#[test]
fn a_line_reads_back_as_it_was_written() {
    check!().with_type::<ShimLine>().for_each(|line| {
        let written = line.to_string();
        assert_eq!(written.parse::<ShimLine>().as_ref(), Ok(line));
    });
}

#[test]
fn a_line_that_reads_prints_as_a_line_that_reads_the_same() {
    check!().with_type::<String>().for_each(|text| {
        if let Ok(line) = text.parse::<ShimLine>() {
            assert_eq!(line.to_string().parse::<ShimLine>(), Ok(line));
        }
    });
}

#[rstest]
#[case::a_read("o /a/b", Some((ShimKind::Observe, "/a/b")))]
#[case::a_stat("s /a/b", Some((ShimKind::Observe, "/a/b")))]
#[case::a_write("w /a", Some((ShimKind::Write, "/a")))]
#[case::a_listing("d /a", Some((ShimKind::List, "/a")))]
#[case::a_bundlers_listing("b /a", Some((ShimKind::BundlerList, "/a")))]
#[case::a_path_with_spaces("o /a b/c d", Some((ShimKind::Observe, "/a b/c d")))]
#[case::no_path_text("c ", Some((ShimKind::Complete, "")))]
#[case::an_unknown_letter("z /a", None)]
#[case::no_space("o/a", None)]
#[case::empty("", None)]
#[case::an_escaped_newline("o /a\\nb", Some((ShimKind::Observe, "/a\nb")))]
#[case::an_escaped_backslash("o /a\\\\b", Some((ShimKind::Observe, "/a\\b")))]
#[case::a_lone_backslash("o /a\\", Some((ShimKind::Observe, "/a\\")))]
fn a_line_is_read_or_refused(
    #[case] text: &str,
    #[case] wanted: Option<(ShimKind, &str)>,
) {
    let read = text.parse::<ShimLine>().ok();
    let expected = wanted.map(|(kind, path)| ShimLine {
        kind,
        path: path.to_owned(),
    });
    assert_eq!(read, expected);
}

#[rstest]
#[case::a_plain_path("/a/b", "o /a/b")]
#[case::a_newline("/a\nb", "o /a\\nb")]
#[case::a_carriage_return("/a\rb", "o /a\\rb")]
#[case::a_backslash("/a\\b", "o /a\\\\b")]
fn a_line_escapes_what_would_break_it(
    #[case] path: &str,
    #[case] written: &str,
) {
    let line = ShimLine {
        kind: ShimKind::Observe,
        path: path.to_owned(),
    };
    assert_eq!(line.to_string(), written);
}
