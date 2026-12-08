//! Properties of the annotation layer.

pub(crate) mod helpers;

use bolero::check;
use tracing_subscriber::layer::SubscriberExt;

use self::helpers::raised::RaisedFields;
use crate::lib_tests::helpers::shared_mocks::CaptureBuffer;
use crate::lib_tests::helpers::shared_mocks::generate_log_levels;
use crate::logging::AnnotationLayer;
use crate::logging::LoggingSetup;
use crate::logging::logging_tests::helpers::logging_captures::CapturedOutput;
use tracing_subscriber::filter::LevelFilter;
use turboshard_setups::protocol::RunAnnotation;

#[test]
fn a_warning_or_error_becomes_an_annotation_with_its_fields_and_reads_back() {
    check!().with_type::<RaisedFields>().for_each(|raised| {
        let logging = LoggingSetup::with_level(LevelFilter::WARN);
        let CapturedOutput { out, .. } =
            CapturedOutput::run_under_subscriber(&logging, || {
                raised.raise_on_current_subscriber();
            });
        let expected = RunAnnotation {
            end_column: None,
            ..raised.annotation.clone()
        };
        let command = expected.render_command(raised.alarm.to_log_level());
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

/// Raises an event at debug level.
fn debug_event() {
    tracing::debug!("m");
}

/// Raises an event at trace level.
fn trace_event() {
    tracing::trace!("m");
}

#[test]
fn an_event_below_info_is_not_annotated_even_without_the_filter() {
    check!().with_type::<bool>().exhaustive().for_each(|_| {
        let out = CaptureBuffer::default();
        let layer = AnnotationLayer::new(out.clone());
        let subscriber = tracing_subscriber::registry().with(layer);
        tracing::subscriber::with_default(subscriber, || {
            debug_event();
            trace_event();
        });
        assert_eq!(out.written_text(), "");
    });
}

#[test]
fn a_field_that_is_no_part_of_an_annotation_is_ignored() {
    check!()
        .with_type::<(String, u64)>()
        .for_each(|(text, number)| {
            let logging = LoggingSetup::with_level(LevelFilter::WARN);
            let CapturedOutput { out, .. } =
                CapturedOutput::run_under_subscriber(&logging, || {
                    tracing::warn!(
                        line = text.as_str(),
                        title = *number,
                        other = *number,
                        "m"
                    );
                });
            assert_eq!(out, "::warning::m\n");
        });
}
