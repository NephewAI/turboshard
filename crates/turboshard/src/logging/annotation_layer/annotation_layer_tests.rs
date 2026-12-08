//! The annotation layer: fields that become annotations, and events that do
//! not.

use bolero::check;
use bolero_generator::TypeGenerator;
use rstest::rstest;
use tracing_subscriber::filter::LevelFilter;
use tracing_subscriber::layer::SubscriberExt;

use crate::lib_tests::helpers::{CaptureBuffer, generate_log_levels};
use crate::logging::logging_tests::helpers::logging_captures::CapturedOutput;
use crate::logging::{AnnotationLayer, LoggingSetup};
use turboshard_setups::protocol::{AnnotationLevel, RunAnnotation};

/// An annotation that the test raises as a tracing event, at error or warning
/// level.
#[derive(Debug, Clone, TypeGenerator)]
struct RaisedFields {
    /// The fields that the event carries.
    annotation: RunAnnotation,
    /// Whether the event is raised at error level rather than warn level.
    as_error: bool,
}

/// An annotation's fields in the borrowed form that tracing takes.
struct AnnotationFields<'a> {
    /// The file that the annotation points at.
    file: Option<&'a str>,
    /// The heading of the annotation.
    title: Option<&'a str>,
    /// The first line of the annotated range.
    line: Option<u32>,
    /// The first column of the annotated range.
    col: Option<u32>,
    /// The last line of the annotated range.
    end_line: Option<u32>,
    /// The message text of the annotation.
    message: &'a str,
}

impl<'a> AnnotationFields<'a> {
    /// Borrows the fields of an annotation.
    fn from_annotation(annotation: &'a RunAnnotation) -> Self {
        Self {
            file: annotation.file.as_ref().map(AsRef::as_ref),
            title: annotation.title.as_ref().map(AsRef::as_ref),
            line: annotation.line.map(|line| line.0),
            col: annotation.col.map(|col| col.0),
            end_line: annotation.end_line.map(|line| line.0),
            message: annotation.message.as_ref(),
        }
    }

    /// Raises the fields as an event at error level.
    fn raise_error(&self) {
        let Self {
            file,
            title,
            line,
            col,
            end_line,
            message,
        } = self;
        tracing::error!(file, title, line, col, end_line, "{message}");
    }

    /// Raises the fields as an event at warn level.
    fn raise_warning(&self) {
        let Self {
            file,
            title,
            line,
            col,
            end_line,
            message,
        } = self;
        tracing::warn!(file, title, line, col, end_line, "{message}");
    }
}

impl RaisedFields {
    /// Raises the event on the current tracing subscriber.
    fn raise_event(&self) {
        let fields = AnnotationFields::from_annotation(&self.annotation);
        if self.as_error {
            fields.raise_error();
        } else {
            fields.raise_warning();
        }
    }

    /// Returns the annotation level that the event maps to.
    fn annotation_level(&self) -> AnnotationLevel {
        if self.as_error {
            AnnotationLevel::Error
        } else {
            AnnotationLevel::Warning
        }
    }
}

#[test]
fn a_warning_or_error_becomes_an_annotation_with_its_fields_and_reads_back() {
    check!().with_type::<RaisedFields>().for_each(|raised| {
        let logging = LoggingSetup::with_level(LevelFilter::WARN);
        let CapturedOutput { out, .. } =
            CapturedOutput::run_under_subscriber(&logging, || {
                raised.raise_event();
            });
        let expected = RunAnnotation {
            end_column: None,
            ..raised.annotation.clone()
        };
        let command = expected.render_command(raised.annotation_level());
        assert_eq!(out, format!("{command}\n"));
    });
}

#[test]
fn an_event_without_a_message_is_not_annotated() {
    check!()
        .with_generator(generate_log_levels())
        .for_each(|level| {
            let logging = LoggingSetup::with_level(*level);
            let CapturedOutput { out, .. } =
                CapturedOutput::run_under_subscriber(&logging, || {
                    tracing::error!(line = 3_u32);
                });
            assert_eq!(out, "");
        });
}

#[test]
fn negative_and_oversized_numbers_clamp_instead_of_failing() {
    check!()
        .with_type::<(i64, u64)>()
        .for_each(|(signed, unsigned)| {
            let logging = LoggingSetup::with_level(LevelFilter::WARN);
            let CapturedOutput { out, .. } =
                CapturedOutput::run_under_subscriber(&logging, || {
                    tracing::warn!(line = *signed, col = *unsigned, "m");
                });
            let line = u32::try_from(*signed).unwrap_or(if *signed < 0 {
                0
            } else {
                u32::MAX
            });
            let col = u32::try_from(*unsigned).unwrap_or(u32::MAX);
            let expected =
                format!("::warning line={line},col={col},endColumn={col}::m\n");
            assert_eq!(out, expected);
        });
}

#[test]
fn an_event_below_info_is_not_annotated_even_without_the_filter() {
    let out = CaptureBuffer::default();
    let layer = AnnotationLayer::new(out.clone());
    let subscriber = tracing_subscriber::registry().with(layer);
    tracing::subscriber::with_default(subscriber, || {
        raise_debug_event();
        raise_trace_event();
    });
    assert_eq!(out.written_text(), "");
}

/// Raises an event at debug level.
fn raise_debug_event() {
    tracing::debug!("m");
}

/// Raises an event at trace level.
fn raise_trace_event() {
    tracing::trace!("m");
}

#[rstest]
#[case::text_for_a_number("not a line", 7)]
#[case::number_for_text("", 0)]
#[case::big_number("42", u64::MAX)]
fn a_field_that_is_no_part_of_an_annotation_is_ignored(
    #[case] text: &str,
    #[case] number: u64,
) {
    let logging = LoggingSetup::with_level(LevelFilter::WARN);
    let CapturedOutput { out, .. } =
        CapturedOutput::run_under_subscriber(&logging, || {
            tracing::warn!(line = text, title = number, other = number, "m");
        });
    assert_eq!(out, "::warning::m\n");
}
