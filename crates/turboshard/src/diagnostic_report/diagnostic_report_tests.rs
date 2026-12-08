//! A diagnostic drawn and annotated.

use rstest::rstest;
use tracing_subscriber::filter::LevelFilter;

use super::DiagnosticReport;
use crate::environment::NoColor;
use crate::lib_tests::helpers::{CaptureBuffer, fail_plan_at};
use crate::logging::LoggingSetup;
use turboshard_config::ConfigError;

#[rstest]
#[case::first_line_in_color(0, 1, NoColor::Unset)]
#[case::deeper_in_color(3, 5, NoColor::Unset)]
#[case::first_line_plain(0, 1, NoColor::Requested)]
#[case::deeper_plain(2, 3, NoColor::Requested)]
fn a_located_failure_is_annotated_and_drawn_once_in_color_unless_asked_not_to(
    #[case] lines: usize,
    #[case] pad: usize,
    #[case] no_color: NoColor,
) {
    let stream = CaptureBuffer::default();
    let subscriber = LoggingSetup::with_level(LevelFilter::ERROR)
        .build_subscriber(stream.clone());
    let failure = fail_plan_at(lines, pad);
    let said = failure.to_string();
    let report = tracing::subscriber::with_default(subscriber, || {
        DiagnosticReport::build_failure_report(&failure, no_color)
    });
    let at = format!(
        "file=c.yml,line={},col={},",
        lines.saturating_add(1),
        pad.saturating_add(3)
    );
    let written = stream.written_text();
    assert!(written.contains(&at), "{written:?}");
    let shown = format!("{report:?}");
    assert!(shown.contains("c.yml:"), "{shown}");
    assert_eq!(shown.matches(&said).count(), 1, "{shown}");
    assert_eq!(shown.contains('\u{1b}'), no_color == NoColor::Unset);
}

#[rstest]
#[case::a_name("nightly")]
#[case::empty("")]
#[case::two_lines("first\nsecond")]
fn a_failure_without_labels_raises_nothing_and_draws_its_message_once(
    #[case] name: &str,
) {
    let stream = CaptureBuffer::default();
    let subscriber = LoggingSetup::with_level(LevelFilter::ERROR)
        .build_subscriber(stream.clone());
    let unknown = ConfigError::UnknownProfile {
        name: name.into(),
        help: String::new(),
    };
    let said = unknown.to_string();
    let report = tracing::subscriber::with_default(subscriber, || {
        DiagnosticReport::build_failure_report(&unknown, NoColor::Requested)
    });
    let shown = format!("{report:?}");
    assert_eq!(stream.written_text(), "");
    assert!(!shown.contains('╭'));
    assert!(shown.contains(said.lines().next().unwrap_or_default()));
}
