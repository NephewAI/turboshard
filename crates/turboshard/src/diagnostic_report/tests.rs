//! Properties of a diagnostic drawn and annotated.

use bolero::check;

use super::DiagnosticReport;
use crate::environment::NoColor;
use crate::logging::LoggingSetup;
use crate::tests::support::{CaptureBuffer, CaseError, fail_plan_at};
use tracing_subscriber::filter::LevelFilter;
use turboshard_config::ConfigError;

#[test]
fn a_located_failure_is_annotated_and_drawn_once_in_color_unless_asked_not_to()
{
    check!()
        .with_generator((0..4usize, 1..6usize, bolero::produce::<NoColor>()))
        .exhaustive()
        .for_each(|(lines, pad, no_color)| {
            let stream = CaptureBuffer::default();
            let subscriber = LoggingSetup::with_level(LevelFilter::ERROR)
                .build_subscriber(stream.clone());
            let failure = fail_plan_at(*lines, *pad)?;
            let said = failure.to_string();
            let report = tracing::subscriber::with_default(subscriber, || {
                DiagnosticReport::build_failure_report(failure, *no_color)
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
            assert_eq!(shown.contains('\u{1b}'), *no_color == NoColor::Unset);
            Ok::<(), CaseError>(())
        });
}

#[test]
fn a_failure_without_labels_raises_nothing_and_draws_its_message_once() {
    check!().with_type::<String>().for_each(|text| {
        let stream = CaptureBuffer::default();
        let subscriber = LoggingSetup::with_level(LevelFilter::ERROR)
            .build_subscriber(stream.clone());
        let unknown = ConfigError::UnknownProfile {
            name: text.as_str().into(),
            help: String::new(),
        };
        let said = unknown.to_string();
        let report = tracing::subscriber::with_default(subscriber, || {
            DiagnosticReport::build_failure_report(
                eyre::Report::new(unknown),
                NoColor::Requested,
            )
        });
        let shown = format!("{report:?}");
        assert_eq!(stream.written_text(), "");
        assert!(!shown.contains('╭'));
        assert!(shown.contains(said.lines().next().unwrap_or_default()));
    });
}
