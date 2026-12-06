//! Properties of a diagnostic drawn and annotated.

use bolero::check;

use super::DiagnosticReport;
use crate::environment::LogLevel;
use crate::environment::NoColor;
use crate::logging::LoggingSetup;
use crate::tests::support::{
    CaptureBuffer, CaseError, fail_plan_at, install_report_hook,
};
use turboshard_config::ConfigError;
use turboshard_setups::protocol::{SourceColumn, SourceLine};

#[test]
fn a_report_is_colored_unless_no_color_asks_for_plain_text() {
    check!()
        .with_generator((0..4usize, 1..6usize, bolero::produce::<NoColor>()))
        .exhaustive()
        .for_each(|(lines, pad, no_color)| {
            let failure = fail_plan_at(*lines, *pad)?;
            let drawn = DiagnosticReport(&failure).render_report(*no_color);
            assert!(drawn.contains("c.yml"), "{drawn}");
            assert_eq!(drawn.contains('\u{1b}'), *no_color == NoColor::Unset);
            Ok::<(), CaseError>(())
        });
}

#[test]
fn a_syntax_error_is_annotated_at_its_file_line_and_column() {
    check!()
        .with_generator((0..4usize, 1..6usize))
        .exhaustive()
        .for_each(|(lines, pad)| {
            let failure = fail_plan_at(*lines, *pad)?;
            let annotations = DiagnosticReport(&failure).to_annotations();
            let [only] = annotations.as_slice() else {
                return Err(CaseError::msg("not one annotation"));
            };
            let place = (only.file.as_deref(), only.line, only.col);
            let want = (
                Some("c.yml"),
                Some(SourceLine::from(*lines)),
                Some(SourceColumn::from(pad.saturating_add(2))),
            );
            assert_eq!(place, want);
            Ok::<(), CaseError>(())
        });
}

#[test]
fn a_located_failure_raises_its_annotations_and_carries_its_snippet() {
    check!()
        .with_generator((0..4usize, 1..6usize))
        .exhaustive()
        .for_each(|(lines, pad)| {
            install_report_hook();
            let stream = CaptureBuffer::default();
            let subscriber = LoggingSetup::with_level(LogLevel::Error)
                .build_subscriber(stream.clone());
            let failure = fail_plan_at(*lines, *pad)?;
            let report = tracing::subscriber::with_default(subscriber, || {
                DiagnosticReport::build_failure_report(
                    failure,
                    "couldn't plan",
                    NoColor::Requested,
                )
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
            Ok::<(), CaseError>(())
        });
}

#[test]
fn a_failure_without_labels_raises_nothing_and_carries_no_snippet() {
    check!().with_type::<String>().for_each(|text| {
        install_report_hook();
        let stream = CaptureBuffer::default();
        let subscriber = LoggingSetup::with_level(LogLevel::Error)
            .build_subscriber(stream.clone());
        let unknown = ConfigError::UnknownProfile {
            name: text.as_str().into(),
            help: String::new(),
        };
        let report = tracing::subscriber::with_default(subscriber, || {
            DiagnosticReport::build_failure_report(
                unknown,
                "couldn't plan",
                NoColor::Requested,
            )
        });
        assert_eq!(stream.written_text(), "");
        assert!(!format!("{report:?}").contains('╭'));
    });
}
