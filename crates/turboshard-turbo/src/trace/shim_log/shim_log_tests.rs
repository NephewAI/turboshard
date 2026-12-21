//! Property tests for the shim's log lines.

use bolero::check;
use rstest::rstest;

use super::*;

#[test]
fn a_line_reads_back_as_it_was_written() {
    check!().with_type::<ShimLine>().for_each(|line| {
        let written = line.to_string();
        if !line.path.contains('\n') {
            assert_eq!(written.parse::<ShimLine>().as_ref(), Ok(line));
        }
    });
}

#[test]
fn a_line_that_reads_keeps_the_text_after_its_letter_and_space() {
    check!().with_type::<String>().for_each(|text| {
        if let Ok(line) = text.parse::<ShimLine>() {
            assert!(text.ends_with(&line.path));
            assert_eq!(
                text.chars().count(),
                line.path.chars().count().saturating_add(2)
            );
        }
    });
}

#[rstest]
#[case::a_read("o /a/b", Some((ShimKind::Observe, "/a/b")))]
#[case::a_stat("s /a/b", Some((ShimKind::Observe, "/a/b")))]
#[case::a_write("w /a", Some((ShimKind::Write, "/a")))]
#[case::a_listing("d /a", Some((ShimKind::List, "/a")))]
#[case::a_path_with_spaces("o /a b/c d", Some((ShimKind::Observe, "/a b/c d")))]
#[case::no_path_text("p ", Some((ShimKind::Announce, "")))]
#[case::an_unknown_letter("z /a", None)]
#[case::no_space("o/a", None)]
#[case::empty("", None)]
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

#[test]
fn processes_that_announce_equal_the_programs_that_started_plus_one() {
    check!().with_type::<(u8, u8, u8)>().for_each(
        |(started, failed, announced)| {
            let kinds =
                std::iter::repeat_n(ShimKind::Exec, usize::from(*started))
                    .chain(std::iter::repeat_n(
                        ShimKind::ExecFailed,
                        usize::from(*failed),
                    ))
                    .chain(std::iter::repeat_n(
                        ShimKind::Announce,
                        usize::from(*announced),
                    ));
            let tally = kinds.fold(ProgramTally::default(), |tally, kind| {
                tally.count_line(&ShimLine {
                    kind,
                    path: String::new(),
                })
            });
            let needed = usize::from(*started)
                .saturating_sub(usize::from(*failed))
                .saturating_add(1);
            assert_eq!(
                tally.count_silent(),
                needed.saturating_sub(usize::from(*announced))
            );
        },
    );
}
