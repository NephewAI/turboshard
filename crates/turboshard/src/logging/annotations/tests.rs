//! Properties of the annotation layer.

mod raised;

use bolero::check;
use tracing_subscriber::layer::SubscriberExt;

use self::raised::Raised;
use crate::environment::{Host, LogLevel};
use crate::logging::Annotations;
use crate::logging::Logging;
use crate::logging::tests::support::{Capture, Captured};
use turboshard_setups::protocol::Annotation;

#[test]
fn a_warning_or_error_becomes_an_annotation_with_its_fields_and_reads_back() {
    check!().with_type::<Raised>().for_each(|raised| {
        let logging = Logging::with(LogLevel::Warn, Host::Github);
        let Captured { out, .. } = Captured::run(&logging, || raised.emit());
        let expected = Annotation {
            end_column: None,
            ..raised.annotation.clone()
        };
        let command = expected.to_command(raised.alarm.level());
        assert_eq!(out, format!("{command}\n"));
    });
}

#[test]
fn an_event_without_a_message_is_not_annotated() {
    check!().with_type::<Host>().for_each(|host| {
        let logging = Logging::with(LogLevel::Warn, *host);
        let Captured { out, .. } =
            Captured::run(&logging, || tracing::error!(line = 3_u32));
        assert_eq!(out, "");
    });
}

#[test]
fn negative_and_oversized_numbers_clamp_instead_of_failing() {
    check!()
        .with_type::<(i64, u64)>()
        .for_each(|(signed, unsigned)| {
            let logging = Logging::with(LogLevel::Warn, Host::Github);
            let Captured { out, .. } = Captured::run(&logging, || {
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

/// An event at debug.
fn debug_event() {
    tracing::debug!("m");
}

/// An event at trace.
fn trace_event() {
    tracing::trace!("m");
}

#[test]
fn an_event_below_info_is_not_annotated_even_without_the_filter() {
    check!().with_type::<bool>().exhaustive().for_each(|_| {
        let out = Capture::default();
        let layer = Annotations::new(out.clone());
        let subscriber = tracing_subscriber::registry().with(layer);
        tracing::subscriber::with_default(subscriber, || {
            debug_event();
            trace_event();
        });
        assert_eq!(out.contents(), "");
    });
}

#[test]
fn a_field_that_is_no_part_of_an_annotation_is_ignored() {
    check!()
        .with_type::<(String, u64)>()
        .for_each(|(text, number)| {
            let logging = Logging::with(LogLevel::Warn, Host::Github);
            let Captured { out, .. } = Captured::run(&logging, || {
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
